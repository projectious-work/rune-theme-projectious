#!/usr/bin/env bash
# Build the documentation site into docs-site/public/.
# Extra arguments are passed to Hugo.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../docs-site"

for tool in hugo go npm; do
  command -v "${tool}" >/dev/null 2>&1 || {
    echo "build-docs: ${tool} is required. In the dev container, run 'aibox apply' on the host." >&2
    exit 1
  }
done

npm ci --no-audit --no-fund
hugo --gc --minify --cleanDestinationDir --panicOnWarning "$@"
# GitHub Pages must serve the files as they are, without Jekyll.
touch public/.nojekyll
