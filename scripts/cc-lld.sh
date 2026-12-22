#!/usr/bin/env bash
# Links with the rust-lld of the active Rust toolchain, on aarch64 Linux.
#
# Cargo calls this script as the linker (.cargo/config.toml). The stable option
# `-C link-self-contained=+linker` is not available on this target.
#
# Usage: cc-lld.sh <arguments for cc>
set -euo pipefail

sysroot="$(rustc --print sysroot)"
exec cc -fuse-ld=lld \
  -B"${sysroot}/lib/rustlib/aarch64-unknown-linux-gnu/bin/gcc-ld" "$@"
