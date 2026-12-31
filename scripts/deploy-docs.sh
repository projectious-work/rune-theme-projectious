#!/usr/bin/env bash
# Build the documentation and the kitchen sink for the browser, and push both to the gh-pages branch.
#
#   scripts/deploy-docs.sh [--dry-run]
#
# --dry-run builds and commits in a temporary clone but pushes nothing.
# The first build of the kitchen sink compiles Rune and takes several minutes.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
branch="gh-pages"
dry_run=false

case "${1:-}" in
  "") ;;
  --dry-run) dry_run=true ;;
  -h | --help)
    echo "usage: deploy-docs.sh [--dry-run]"
    echo "Build the documentation and push it to gh-pages; --dry-run pushes nothing."
    exit 0
    ;;
  *)
    echo "usage: deploy-docs.sh [--dry-run]" >&2
    exit 2
    ;;
esac

cd "${root}"
if [[ -n "$(git status --porcelain)" ]]; then
  echo "deploy-docs: commit or stash your changes first." >&2
  exit 1
fi
if [[ "${dry_run}" == false ]]; then
  git fetch --quiet origin main
  if [[ "$(git rev-parse HEAD)" != "$(git rev-parse FETCH_HEAD)" ]]; then
    echo "deploy-docs: HEAD must be the pushed main branch." >&2
    exit 1
  fi
fi

remote="$(git remote get-url origin)"
source_commit="$(git rev-parse --short HEAD)"
author_name="$(git config user.name)"
author_email="$(git config user.email)"

"${root}/scripts/build-docs.sh"
"${root}/scripts/demo-web.sh"

work="$(mktemp -d)"
trap 'rm -rf -- "${work}"' EXIT
git init --quiet "${work}"
cd "${work}"
git remote add origin "${remote}"

# --exit-code returns 2 when the branch does not exist; any other failure stops.
status=0
git ls-remote --exit-code --heads origin "refs/heads/${branch}" >/dev/null || status=$?
case "${status}" in
  0)
    git fetch --quiet --depth 1 origin "${branch}"
    git checkout --quiet -b "${branch}" FETCH_HEAD
    git rm -r --quiet --ignore-unmatch .
    ;;
  2) git checkout --quiet --orphan "${branch}" ;;
  *)
    echo "deploy-docs: cannot read ${remote}." >&2
    exit 1
    ;;
esac

cp -R "${root}/docs-site/public/." .
# The page kitchen-sink.md links to this folder.
mkdir -p kitchen-sink/live
cp -R "${root}/demo/target/web/." kitchen-sink/live/
git add -A
if git diff --cached --quiet; then
  echo "The published documentation is already up to date."
  exit 0
fi
git -c user.name="${author_name}" -c user.email="${author_email}" \
  commit --quiet -m "docs: publish ${source_commit}"

if [[ "${dry_run}" == true ]]; then
  git show --stat --oneline HEAD | tail -5
  echo "Dry run: nothing was pushed."
else
  git push --quiet origin "${branch}"
  echo "Pushed the documentation to ${branch}."
fi
