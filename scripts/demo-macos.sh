#!/usr/bin/env bash
# Builds and runs the theme demo on macOS in one go, and prints a report to paste back.
# Works with the Bash 3.2 that macOS ships. Everything it creates is in demo/target/macos/.
set -uo pipefail

usage="usage: demo-macos.sh [--no-window] [--help]

  --no-window   build and run the checks, but do not open the window
  --help        show this help

The report is printed and saved to demo/target/macos/report.txt."

window=true
for arg in "$@"; do
  case "$arg" in
    --no-window) window=false ;;
    -h | --help)
      printf '%s\n' "$usage"
      exit 0
      ;;
    *)
      printf 'error: unknown option %s\n%s\n' "$arg" "$usage" >&2
      exit 2
      ;;
  esac
done

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
out="$root/demo/target/macos"
report="$out/report.txt"
log="$out/step.log"
mkdir -p "$out" || exit 1
: >"$report"

say() { printf '%s\n' "$*" | tee -a "$report"; }

finish() {
  say "status: $1"
  say "===== END: copy up to here ====="
  printf '\nSaved to %s\nTo copy it: pbcopy < "%s"\n' "$report" "$report"
  exit "$2"
}

# Prints what a reader needs to find the cause: every compiler error, then the end of the log.
fail() {
  say ""
  say "FAILED STEP: $1"
  say "--- errors ---"
  grep -nE -A 14 '^(error|thread .* panicked)' "$log" | head -n 160 | tee -a "$report"
  say "--- last 60 lines ---"
  tail -n 60 "$log" | tee -a "$report"
  finish "FAILED at: $1" 1
}

# run NAME COMMAND...: shows the output, keeps it in the log, and stops with a report on failure.
run() {
  local name=$1 start=$SECONDS
  shift
  printf '\n>>> %s\n' "$name"
  "$@" 2>&1 | tee "$log"
  local status=${PIPESTATUS[0]}
  if [ "$status" -ne 0 ]; then
    say "$name: exit status $status after $((SECONDS - start)) s"
    fail "$name"
  fi
  say "$name: ok, $((SECONDS - start)) s"
}

say "===== BEGIN: copy from here ====="
say "commit: $(git -C "$root" rev-parse --short HEAD 2>/dev/null || echo unknown)"
say "macOS: $(sw_vers -productVersion 2>/dev/null || echo "not macOS, $(uname -s)") ($(uname -m))"
say "machine: $(sysctl -n machdep.cpu.brand_string 2>/dev/null || echo unknown), $(sysctl -n hw.ncpu 2>/dev/null || echo "?") cores, $(($(sysctl -n hw.memsize 2>/dev/null || echo 0) / 1073741824)) GB"

: >"$log"
if [ "$(uname -s)" != Darwin ]; then
  echo "error: this script is for macOS" >"$log"
  fail "check the system"
fi
if ! xcode-select -p >"$log" 2>&1; then
  echo "error: the Apple command line tools are missing; run: xcode-select --install" >>"$log"
  fail "find the Apple command line tools"
fi

# Use rustup if it is there. Otherwise install Rust inside the output folder only.
if ! command -v rustup >/dev/null 2>&1 && [ -x "$HOME/.cargo/bin/rustup" ]; then
  PATH="$HOME/.cargo/bin:$PATH"
fi
if ! command -v rustup >/dev/null 2>&1; then
  export RUSTUP_HOME="$out/rustup" CARGO_HOME="$out/cargo"
  PATH="$CARGO_HOME/bin:$PATH"
  if [ ! -x "$CARGO_HOME/bin/rustup" ]; then
    run "download the Rust installer" curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$out/rustup-init.sh"
    run "install Rust in demo/target/macos" sh "$out/rustup-init.sh" -y --no-modify-path --profile minimal --default-toolchain none
  fi
fi
export PATH

# A separate target folder: the dev container builds Linux files in the same checkout.
export CARGO_TARGET_DIR="$out/build" CARGO_TERM_COLOR=never
cd "$root/demo" || exit 1

run "install the Rust toolchain" rustup toolchain install 1.99.1 --profile minimal --component clippy,rustfmt --target wasm32-unknown-unknown --no-self-update
say "rust: $(rustc --version 2>&1)"
printf '\nThe first build compiles all of Rune and can take several minutes.\n'
run "build" cargo build --release --locked
run "checks without window" "$CARGO_TARGET_DIR/release/theme-demo" --check
tee -a "$report" <"$log" >/dev/null

if $window; then
  printf '\nThe window opens and measures by itself for a few seconds. Keep it in front.\nLook around afterwards, then close it to finish the report.\n'
  run "window" env THEME_DEMO_AUTORUN=1 "$CARGO_TARGET_DIR/release/theme-demo"
  if ! grep -q 'BEGIN THEME DEMO REPORT' "$log"; then
    echo "error: the window closed before the measurement finished" >>"$log"
    fail "measure in the window"
  fi
  tee -a "$report" <"$log" >/dev/null
fi
finish "ok" 0
