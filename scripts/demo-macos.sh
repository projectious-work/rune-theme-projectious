#!/usr/bin/env bash
# Builds the kitchen sink, every standard component of Rune in the projectious.work theme, as a Mac
# app and opens it. Prints a report to paste back if something fails.
# Works with the Bash 3.2 that macOS ships. Everything it creates is in demo/target/macos/.
set -uo pipefail

usage="usage: demo-macos.sh [--no-window | --measure] [--help]

  (no option)   build, check and open the kitchen sink
  --no-window   build and check, but do not open a window
  --measure     open the theme demo instead, which measures frame times
  --help        show this help

The report is printed and saved to demo/target/macos/report.txt."

window=kitchen-sink
for arg in "$@"; do
  case "$arg" in
    --no-window) window=none ;;
    --measure) window=measure ;;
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
  if [[ "$status" -ne 0 ]]; then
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
if [[ "$(uname -s)" != Darwin ]]; then
  echo "error: this script is for macOS" >"$log"
  fail "check the system"
fi
if ! xcode-select -p >"$log" 2>&1; then
  echo "error: the Apple command line tools are missing; run: xcode-select --install" >>"$log"
  fail "find the Apple command line tools"
fi

# Use rustup if it is there. Otherwise install Rust inside the output folder only.
if ! command -v rustup >/dev/null 2>&1 && [[ -x "$HOME/.cargo/bin/rustup" ]]; then
  PATH="$HOME/.cargo/bin:$PATH"
fi
if ! command -v rustup >/dev/null 2>&1; then
  export RUSTUP_HOME="$out/rustup" CARGO_HOME="$out/cargo"
  PATH="$CARGO_HOME/bin:$PATH"
  if [[ ! -x "$CARGO_HOME/bin/rustup" ]]; then
    run "download the Rust installer" curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$out/rustup-init.sh"
    run "install Rust in demo/target/macos" sh "$out/rustup-init.sh" -y --no-modify-path --profile minimal --default-toolchain none
  fi
fi
export PATH

# A separate target folder: the dev container builds Linux files in the same checkout.
export CARGO_TARGET_DIR="$out/build" CARGO_TERM_COLOR=never
KITCHEN_SINK_COMMIT=$(git -C "$root" rev-parse --short HEAD 2>/dev/null || echo unknown)
export KITCHEN_SINK_COMMIT
cd "$root/demo" || exit 1

run "install the Rust toolchain" rustup toolchain install 1.99.1 --profile minimal --component clippy,rustfmt --target wasm32-unknown-unknown --no-self-update
say "rust: $(rustc --version 2>&1)"
printf '\nThe first build compiles all of Rune and can take several minutes.\n'
run "build" cargo build --release --locked --workspace
run "checks without window" "$CARGO_TARGET_DIR/release/theme-demo" --check
tee -a "$report" <"$log" >/dev/null

# An app bundle, so that macOS shows a name in the menu bar and the Dock.
app="$out/projectious kitchen sink.app"
mkdir -p "$app/Contents/MacOS" || exit 1
cp "$CARGO_TARGET_DIR/release/kitchen-sink" "$app/Contents/MacOS/kitchen-sink" || exit 1
cat >"$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>kitchen-sink</string>
  <key>CFBundleIdentifier</key><string>work.projectious.kitchen-sink</string>
  <key>CFBundleName</key><string>projectious kitchen sink</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
run "sign the app for this Mac" codesign --force --sign - "$app"
say "app: $app"

if [[ "$window" = kitchen-sink ]]; then
  printf '\nThe kitchen sink opens.\nFor a report on what it draws and what that costs, press "Measure" at the bottom left: the app starts again\nand records. Leave mouse and keyboard alone for two minutes, then close the window to finish the report.\n'
  # The app writes the logs of each measurement to a new folder beside itself, and nothing without one.
  newest() { find "$out/logs" -mindepth 1 -maxdepth 1 -type d -name '20*' 2>/dev/null | sort | tail -n 1; }
  earlier=$(newest)
  run "kitchen sink" "$app/Contents/MacOS/kitchen-sink"
  session=$(newest)
  if [[ "$session" != "$earlier" ]] && [[ -s "$session/summary.md" ]]; then
    say "logs: $session"
    # One file for sending; the app may have made it before its last lines.
    zip="kitchen-sink-$(basename "$session").zip"
    (cd "$session" && /usr/bin/zip -q -X "$zip" summary.md samples.jsonl frames.jsonl gpu-check.txt)
    if [[ -s "$session/$zip" ]]; then say "zip: $session/$zip"; fi
    tee -a "$report" <"$session/summary.md"
  else
    say "logs: none, nothing was measured"
  fi
elif [[ "$window" = measure ]]; then
  printf '\nThe window opens and measures by itself for a few seconds. Keep it in front.\nLook around afterwards, then close it to finish the report.\n'
  run "window" env THEME_DEMO_AUTORUN=1 "$CARGO_TARGET_DIR/release/theme-demo"
  if ! grep -q 'BEGIN THEME DEMO REPORT' "$log"; then
    echo "error: the window closed before the measurement finished" >>"$log"
    fail "measure in the window"
  fi
  tee -a "$report" <"$log" >/dev/null
fi
finish "ok" 0
