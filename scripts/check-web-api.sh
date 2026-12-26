#!/usr/bin/env bash
# Starts the built `cascade` binary with the HTTP API on a throwaway node and fails unless the API answers, so no release ships a binary that cannot serve it.
# Usage: scripts/check-web-api.sh PATH_TO_CASCADE
set -euo pipefail

binary=${1:?usage: check-web-api.sh PATH_TO_CASCADE}
port=17842
node=$(mktemp -d)
daemon=""
cleanup() {
  [ -z "$daemon" ] || { kill "$daemon" 2>/dev/null || true; wait "$daemon" 2>/dev/null || true; }
  rm -rf "$node"
}
trap cleanup EXIT

mkdir -p "$node/config" "$node/files" "$node/mount"
cat > "$node/config/config.toml" <<CONFIG
[backends.files]
mount = "files"
type = "local"

[mount]
point = "$node/mount"

[p2p]
enabled = true
exposure = "lan-only"
CONFIG
printf 'type = "local"\nroot_path = "%s"\n' "$node/files" > "$node/config/files.toml"

"$binary" --config "$node/config" start --no-mount --web --web-bind "127.0.0.1:$port" > "$node/daemon.log" 2>&1 &
daemon=$!

# One request a second for as long as the daemon runs, up to a minute: a cold runner starts slowly.
for _ in $(seq 60); do
  if curl --silent --fail --max-time 5 "http://127.0.0.1:$port/v1/health" > /dev/null; then
    echo "the HTTP API answers"
    exit 0
  fi
  kill -0 "$daemon" 2>/dev/null || break
  sleep 1
done

echo "the HTTP API did not answer" >&2
cat "$node/daemon.log" >&2
exit 1
