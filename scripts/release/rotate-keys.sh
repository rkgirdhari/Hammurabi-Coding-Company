#!/usr/bin/env bash
# scripts/release/rotate-keys.sh — canonical entrypoint per checklist R06
# Delegates to top-level scripts/rotate-keys.sh
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec bash "${SCRIPT_DIR}/../rotate-keys.sh" "$@"
