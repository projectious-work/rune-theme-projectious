#!/usr/bin/env bash
# Preview the documentation site with live reload.
#
#   SERVE_PORT=1317      port
#   SERVE_BIND=0.0.0.0   address; the default is reachable from outside a container
set -euo pipefail

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
  echo "usage: serve-docs.sh [hugo arguments]"
  echo "Preview the documentation site. SERVE_PORT and SERVE_BIND set the address. Other arguments go to Hugo."
  exit 0
fi

cd "$(dirname "${BASH_SOURCE[0]}")/../docs-site"

for tool in hugo go npm; do
  command -v "${tool}" >/dev/null 2>&1 || {
    echo "serve-docs: ${tool} is required. In the dev container, run 'aibox apply' on the host." >&2
    exit 1
  }
done

port="${SERVE_PORT:-1317}"
npm ci --no-audit --no-fund
exec hugo server --buildDrafts --disableFastRender \
  --bind "${SERVE_BIND:-0.0.0.0}" --port "${port}" \
  --baseURL "http://localhost:${port}/rune-theme-projectious/" "$@"
