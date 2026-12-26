#!/usr/bin/env bash
# Throwaway: runs the two NFS mount tests from binaries that were built elsewhere. The commands are those of the nfs-kernel-client job.
set -euxo pipefail
cd "$(dirname "$0")"
sw_vers
uname -a
shasum -a 256 kernel_client host_mount
vtool -show-build kernel_client | grep -E "minos|sdk" || true
./kernel_client --ignored --test-threads=1 --nocapture
sudo -n ./host_mount --ignored --test-threads=1 --nocapture
sw_vers
