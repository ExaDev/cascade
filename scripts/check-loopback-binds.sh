#!/usr/bin/env bash
# Fail when a test of the given packages listens or receives on an address other than loopback: a desktop firewall asks its user about every test binary that does. Linux only (strace).
# A socket that is bound and closed unused, or only connected to learn a route (as QUIC's probes are), accepts nothing and is not counted.
set -euo pipefail

cargo test --no-run "$@"
trace=$(mktemp)
trap 'rm -f "$trace"' EXIT
strace -f -qq -e trace=bind,listen,recvfrom,recvmsg,recvmmsg,close -o "$trace" cargo test "$@"

# A trace with no bind at all means nothing was watched, not that nothing was bound.
grep -q 'sa_family=AF_INET' "$trace"
awk '
  !match($0, /(bind|listen|recvfrom|recvmsg|recvmmsg|close)\([0-9]+/) { next }
  { split(substr($0, RSTART, RLENGTH), call, "("); fd = call[2] }
  call[1] == "close" { delete wide[fd]; next }
  call[1] == "bind" {
    delete wide[fd]
    if ($0 ~ /sa_family=AF_INET6?,/ && $0 !~ /inet_addr\("127\.|"::1"|"::ffff:127\./) wide[fd] = $0
    next
  }
  fd in wide { print wide[fd]; delete wide[fd]; found = 1 }
  END { if (found) { print "error: the sockets above are not on loopback"; exit 1 } }
' "$trace" >&2
