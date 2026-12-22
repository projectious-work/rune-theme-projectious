#!/usr/bin/env bash
# Builds the theme demo for the browser (WebAssembly) into demo/target/web/, or serves that folder.
# Building needs Bash 4, Python 3.11 and rustup, as in the dev container. Serving needs only Python 3.
set -euo pipefail

usage="usage: demo-web.sh [--serve [PORT]] [--help]

  (no option)     build demo/target/web/
  --serve [PORT]  serve the built folder on http://localhost:PORT/ (8000 by default)
  --help          show this help"

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
web="$root/demo/target/web"

case "${1:-}" in
  "") ;;
  --serve)
    port=${2:-8000}
    if [ ! -f "$web/index.html" ]; then
      echo "error: $web is not built; run scripts/demo-web.sh in the dev container first" >&2
      exit 1
    fi
    echo "Open http://localhost:$port/?autorun in Chrome, Edge, Safari or Firefox. Stop with Ctrl+C."
    exec python3 -m http.server "$port" --bind 127.0.0.1 --directory "$web"
    ;;
  -h | --help)
    printf '%s\n' "$usage"
    exit 0
    ;;
  *)
    printf 'error: unknown option %s\n%s\n' "$1" "$usage" >&2
    exit 2
    ;;
esac

cd "$root/demo"
target=${CARGO_TARGET_DIR:-$root/demo/target}
export CARGO_TARGET_DIR=$target

# The command line tool must have exactly the version of the library in the lock file.
version=$(python3 -c '
import tomllib
packages = tomllib.load(open("Cargo.lock", "rb"))["package"]
print(next(p["version"] for p in packages if p["name"] == "wasm-bindgen"))')
tools="$target/tools"
if [ "$("$tools/bin/wasm-bindgen" --version 2>/dev/null || true)" != "wasm-bindgen $version" ]; then
  cargo install wasm-bindgen-cli --version "$version" --locked --root "$tools" --target-dir "$target/tools-build"
fi
export PATH="$tools/bin:$PATH"

# Rune's own build script, from the exact revision that the demo compiles.
cargo fetch --locked
rune=$(cargo metadata --format-version 1 --locked | python3 -c '
import json, pathlib, sys
packages = json.load(sys.stdin)["packages"]
manifest = next(p["manifest_path"] for p in packages if p["name"] == "rune")
print(pathlib.Path(manifest).parents[2])')
"$rune/scripts/web-build.sh" theme-demo --out "$web"
echo "Built $web. To open it: scripts/demo-web.sh --serve"
