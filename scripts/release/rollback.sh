#!/usr/bin/env bash
# scripts/release/rollback.sh — canonical entrypoint per checklist R05
# Delegates to top-level scripts/rollback.sh
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec bash "${SCRIPT_DIR}/../rollback.sh" "$@"
