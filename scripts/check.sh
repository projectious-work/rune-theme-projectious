#!/usr/bin/env bash
# Runs every local check, in the order of rune-theme-architecture@v2, and stops at the first
# failure. It needs no network once the toolchain and the dependencies are present.
#
# The first run compiles Rune and takes several minutes; later runs reuse the build.
# Needs Bash, the toolchain of rust-toolchain.toml, and Python 3.11 or later.
#
# Usage: check.sh [-h|--help]
set -euo pipefail

usage() {
  echo "usage: check.sh"
  echo "Run all local checks. Exits with a status other than 0 if one fails."
}

# Prints how much the checks below cover, and fails if a part is empty: a check that found nothing
# to check has not passed (VER-045).
check_selection() {
  local packages rust_files brand_files
  packages="$(cargo tree --locked --workspace --depth 0 --prefix none --format '{p}' | grep -c .)" || true
  rust_files="$(git ls-files -- '*.rs' | grep -c .)" || true
  brand_files="$(git ls-files -- brand/ | grep -c .)" || true
  echo "${packages} packages, ${rust_files} Rust files, ${brand_files} brand files"
  if ((packages == 0 || rust_files == 0 || brand_files == 0)); then
    echo "error: a part of the repository to check is empty" >&2
    return 1
  fi
}

# Runs all tests, prints how many ran, and fails if there were none.
check_tests() {
  cargo test --locked --workspace --all-features 2>&1 | awk '
    { print; fflush() }
    /^test result: / { ran += $4 + $6 }
    END {
      print ran + 0 " tests ran"
      if (ran == 0) { print "error: no test ran"; exit 1 }
    }'
}

# Fails unless `rune` and `rune-kit` come from the one revision that the root Cargo.toml names, and
# the theme crate with default features has only the dependencies it may have.
check_one_rune() {
  local revisions workspace theme package
  revisions="$(grep -oE 'rev = "[0-9a-f]{40}"' Cargo.toml | grep -oE '[0-9a-f]{40}' | sort -u)"
  if [[ ! "${revisions}" =~ ^[0-9a-f]{40}$ ]]; then
    echo "error: Cargo.toml: names no Rune revision, or more than one" >&2
    return 1
  fi

  workspace="$(cargo tree --locked --workspace --all-features --prefix none --format '{p}')"
  theme="$(cargo tree --locked -p rune-theme-projectious -e normal,build --prefix none \
    --format '{p} features={f}')"
  for package in rune rune-kit; do
    one_revision "${package}" "${revisions}" "${workspace}" || return 1
    one_revision "${package}" "${revisions}" "${theme}" || return 1
  done

  if grep -E '^(rune-kit-extended|xtask) ' <<<"${theme}"; then
    echo "error: the theme crate depends on the package above" >&2
    return 1
  fi
  if grep -E '^rune-kit .* features=(.*,)?(default|syntax|studio)(,|$| )' <<<"${theme}"; then
    echo "error: the theme crate turns on a default feature of rune-kit" >&2
    return 1
  fi
  echo "2 packages checked in 2 dependency trees"
}

# Fails unless the package tree $3 has package $1 from revision $2 only.
one_revision() {
  local package="$1" revision="$2" tree="$3" found
  found="$(grep -E "^${package} v" <<<"${tree}" | grep -oE '\?rev=[^)]*' | sort -u)" || true
  if [[ "${found}" != "?rev=${revision}#"* || "${found}" == *$'\n'* ]]; then
    echo "error: ${package}: expected revision ${revision}, but found: ${found:-none}" >&2
    return 1
  fi
}

# Fails if compatibility.toml differs from the files that decide the tested versions.
check_compatibility() {
  python3 - <<'PYTHON'
import re
import sys
import tomllib


def read(path):
    with open(path, "rb") as file:
        return tomllib.load(file)


tested = read("compatibility.toml")
current = tested["combination"][0]
sources = {}
for package in read("Cargo.lock")["package"]:
    if package["name"] in ("rune", "rune-kit", "rune-kit-extended"):
        revision = re.fullmatch(r"git\+.*#([0-9a-f]{40})", package.get("source", ""))
        sources.setdefault(package["name"], []).append(revision and revision[1])

expected = {
    "schema": ([1], [tested["schema"]]),
    "toolchain": (
        [read("rust-toolchain.toml")["toolchain"]["channel"]],
        [tested["toolchain"]],
    ),
    "rune": (sources.get("rune"), [current["rune"]]),
    "rune (rune-kit)": (sources.get("rune-kit"), [current["rune"]]),
    "extended": (sources.get("rune-kit-extended", ["none"]), [current["extended"]]),
    "brand": (
        [s["tag"] for s in read("brand/source.toml")["source"] if s["id"] == "brand"],
        [current["brand"]],
    ),
    "features": (
        sorted(set(read("Cargo.toml").get("features", {})) - {"default"}),
        sorted(current["features"]),
    ),
}
wrong = [key for key, (actual, recorded) in expected.items() if actual != recorded]
for key in wrong:
    actual, recorded = expected[key]
    print(f"error: compatibility.toml: {key} is {recorded}, but the repository has {actual}", file=sys.stderr)
print(f"{len(expected)} entries checked")
sys.exit(bool(wrong))
PYTHON
}

# Prints the name of a check, then runs it.
run() {
  local name="$1"
  shift
  echo "== ${name}"
  "$@"
}

main() {
  case "${1:-}" in
    "") ;;
    -h | --help)
      usage
      return 0
      ;;
    *)
      usage >&2
      return 2
      ;;
  esac
  cd "$(dirname "${BASH_SOURCE[0]}")/.."

  run selection check_selection
  run format cargo fmt --all --check
  run brand-values cargo run --locked -p xtask -- brand-tokens --check
  run brand-icons cargo run --locked -p xtask -- brand-icons --check
  run lint cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
  run documentation env RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
  run tests check_tests
  run default-build cargo check --locked -p rune-theme-projectious
  # Without the tests, whose dependencies turn on more features of rune-kit-extended.
  run extended-build cargo check --locked -p rune-theme-projectious --features extended
  run charts-build cargo check --locked -p rune-theme-projectious --features charts
  run one-rune check_one_rune
  run compatibility check_compatibility
  run standards python3 .standards/standards.py check
  run standards-specs python3 .standards/standards.py check-specs
  echo "all checks passed"
}

main "$@"
