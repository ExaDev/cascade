#!/usr/bin/env bash
# Fail when a test of the given packages binds an address other than loopback: a desktop firewall asks its user about every test binary that does. Linux only (strace).
set -euo pipefail

cargo test --no-run "$@"
trace=$(mktemp)
trap 'rm -f "$trace"' EXIT
strace -f -qq -e trace=bind -o "$trace" cargo test "$@"

# A trace with no bind at all means nothing was watched, not that nothing was bound.
grep -q 'sa_family=AF_INET' "$trace"
if grep -E 'sa_family=AF_INET6?,' "$trace" | grep -vE 'inet_addr\("127\.|inet_pton\(AF_INET6, "(::1|::ffff:127\.[0-9.]+)"'; then
  echo "error: the binds above are not loopback" >&2
  exit 1
fi
