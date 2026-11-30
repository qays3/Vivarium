#!/usr/bin/env bash
set -euo pipefail

PROFILE="${1:-linux-elf}"
OUT="${2:-images/out/${PROFILE}}"
TOOLS="radare2 strace ltrace tshark file binutils python3"

mkdir -p "${OUT}"
debootstrap --variant=minbase --include="${TOOLS// /,}" stable "${OUT}/rootfs" http://deb.debian.org/debian
install -m 0755 target/x86_64-unknown-linux-musl/release/vivarium-agent "${OUT}/rootfs/usr/local/bin/vivarium-agent"
tar -C "${OUT}/rootfs" -czf "${OUT}/rootfs.tar.gz" .
printf 'built %s\n' "${OUT}/rootfs.tar.gz"
