#!/usr/bin/env bash
# Builds the kitchen sink for the browser (WebAssembly) into demo/target/web/, or serves that folder.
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
    if [[ ! -f "$web/index.html" ]]; then
      echo "error: $web is not built; run scripts/demo-web.sh in the dev container first" >&2
      exit 1
    fi
    echo "Open http://localhost:$port/ in Chrome, Edge, Safari or Firefox. Stop with Ctrl+C."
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
if [[ "$("$tools/bin/wasm-bindgen" --version 2>/dev/null || true)" != "wasm-bindgen $version" ]]; then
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
"$rune/scripts/web-build.sh" kitchen-sink --out "$web"

# Rune adds a spell checker, which needs dictionaries that the kitchen sink does not have. Its crate `spellbook` is
# under MPL-2.0, which needs a review before we publish it (SSC-009), so the folder goes without it.
rm -f -- "$web"/spell.*.wasm

# The folder contains fonts, icons, parts of Rune and other crates, so it carries their license texts
# (THIRD_PARTY_NOTICES.md). A text that several parts share appears once.
python3 - "$root" "$rune" "$web/licenses.txt" <<'PYTHON'
import json
import pathlib
import re
import subprocess
import sys

root, rune, out = map(pathlib.Path, sys.argv[1:])


def crates(name, manifest):
    """Every crate that the package `name` needs, directly or not, without those for tests and build scripts only."""
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", str(manifest)]
    command += ["--filter-platform", "wasm32-unknown-unknown"]
    data = json.loads(subprocess.run(command, check=True, stdout=subprocess.PIPE).stdout)
    packages = {package["id"]: package for package in data["packages"]}
    nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
    start = next(id for id, package in packages.items() if package["name"] == name)
    used, waiting = {start}, [start]
    while waiting:
        for dependency in nodes[waiting.pop()]["deps"]:
            needed = any(kind["kind"] is None for kind in dependency["dep_kinds"])
            if needed and dependency["pkg"] not in used:
                used.add(dependency["pkg"])
                waiting.append(dependency["pkg"])
    return {id: packages[id] for id in used}


# Rune compiles the module for formulas separately, from crates of its own.
used = crates("kitchen-sink", root / "demo/Cargo.toml")
used |= crates("ratex-math-wasm", rune / "tools/ratex-math-wasm/Cargo.toml")
texts = {}
undocumented = []


def add(part, path):
    texts.setdefault(path.read_text(encoding="utf-8").strip(), []).append(part)


add("rune-theme-projectious", root / "LICENSE")
add("Notices of rune-theme-projectious", root / "THIRD_PARTY_NOTICES.md")
for path in sorted((root / "brand/fonts/licenses").glob("*.txt")):
    add(f"Font: {path.stem.removesuffix('-OFL')}", path)
add("Tabler Icons", root / "brand/icons/LICENSE")
add("Rune's component gallery", root / "demo/kitchen-sink/LICENSE-RUNE")
add("Rune", rune / "LICENSE")
add("Notices of Rune", rune / "THIRD_PARTY_NOTICES.md")

is_text = re.compile(r"(.*-)?(licen[cs]e|ofl|copying)([-_.].*)?|(.*_)?notices?(\..*)?", re.IGNORECASE)
for package in sorted(used.values(), key=lambda package: (package["name"], package["version"])):
    folder = pathlib.Path(package["manifest_path"]).parent
    if folder.is_relative_to(root):
        continue
    files = [
        file
        for file in sorted(folder.rglob("*"))
        if file.is_file() and file.suffix in ("", ".md", ".txt") and is_text.fullmatch(file.name)
    ]
    # Rune's own crates are under the license of Rune, above.
    if not files and not folder.is_relative_to(rune):
        if not package["license"]:
            sys.exit(f"error: {package['name']} {package['version']} names no license and has no text in {folder}")
        undocumented.append(f"{package['name']} {package['version']}: {package['license']}, {package['repository']}")
    for file in files:
        add(f"{package['name']} {package['version']}", file)

line = "=" * 80
blocks = [f"{line}\n{', '.join(dict.fromkeys(parts))}\n{line}\n\n{text}\n" for text, parts in texts.items()]
if undocumented:
    title = "Crates that come without a license file, with the license that they declare"
    blocks.append(f"{line}\n{title}\n{line}\n\n" + "\n".join(undocumented) + "\n")
out.write_text("Licenses of the parts of this kitchen sink\n\n" + "\n".join(blocks), encoding="utf-8")
print(f"{len(blocks)} license texts for {len(used)} crates in {out}")
PYTHON
echo "Built $web. To open it: scripts/demo-web.sh --serve"
