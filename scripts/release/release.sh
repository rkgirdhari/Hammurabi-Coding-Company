#!/usr/bin/env bash
# scripts/release/release.sh — canonical entrypoint per checklist R04
# Delegates to top-level scripts/release.sh
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec bash "${SCRIPT_DIR}/../release.sh" "$@"
