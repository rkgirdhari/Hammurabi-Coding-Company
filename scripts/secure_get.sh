#!/usr/bin/env bash
# AUTARCH Secure Secret Loader — scripts/secure_get.sh
# Step 2 — Secure Secrets (OS Store)
# Article V.1 — Production secrets stored in OS Secret Store only.
#
# Usage:
#   source scripts/secure_get.sh
#   VENICE_KEY=$(secure_get "VENICE_API_KEY")
#
# OS support:
#   macOS  — Keychain (security command)
#   Linux  — Secret Service via secret-tool, or pass
#   Windows — Credential Manager via PowerShell (run in WSL or Git Bash)

set -euo pipefail

BUILD_TARGET="${AUTARCH_BUILD_TARGET:-production}"

secure_get() {
    local key="$1"
    local service="autarch-os"

    if [[ "$BUILD_TARGET" == "dev" || "$BUILD_TARGET" == "local" ]]; then
        # Dev fallback: check environment variable first
        if [[ -n "${!key:-}" ]]; then
            echo "${!key}"
            return 0
        fi
        # Then check .env file
        if [[ -f ".env" ]]; then
            local val
            val=$(grep "^${key}=" .env 2>/dev/null | cut -d'=' -f2- | tr -d '"' || true)
            if [[ -n "$val" ]]; then
                echo "$val"
                return 0
            fi
        fi
    fi

    # Production: OS Secret Store only
    case "$(uname -s)" in
        Darwin)
            # macOS Keychain
            security find-generic-password -s "$service" -a "$key" -w 2>/dev/null || {
                echo "ERROR: Secret '$key' not found in macOS Keychain." >&2
                echo "       Add with: security add-generic-password -s '$service' -a '$key' -w 'VALUE'" >&2
                exit 1
            }
            ;;
        Linux)
            # Try secret-tool (GNOME Keyring)
            if command -v secret-tool &>/dev/null; then
                secret-tool lookup service "$service" username "$key" 2>/dev/null || {
                    # Try pass
                    if command -v pass &>/dev/null; then
                        pass "autarch/$key" 2>/dev/null || {
                            echo "ERROR: Secret '$key' not found in secret-tool or pass." >&2
                            exit 1
                        }
                    else
                        echo "ERROR: Secret '$key' not found. Install secret-tool or pass." >&2
                        exit 1
                    fi
                }
            fi
            ;;
        CYGWIN*|MINGW*|MSYS*)
            # Windows Credential Manager via PowerShell
            powershell.exe -Command "
                \$cred = Get-StoredCredential -Target '${service}/${key}' -ErrorAction SilentlyContinue
                if (\$cred) { \$cred.GetNetworkCredential().Password } else { exit 1 }
            " 2>/dev/null || {
                echo "ERROR: Secret '$key' not in Windows Credential Manager." >&2
                echo "       Add with: cmdkey /generic:${service}/${key} /user:autarch /pass:VALUE" >&2
                exit 1
            }
            ;;
        *)
            echo "ERROR: Unsupported OS for secure secret store." >&2
            exit 1
            ;;
    esac
}

# If called directly (not sourced), print usage
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    if [[ $# -eq 0 ]]; then
        echo "Usage: source scripts/secure_get.sh && secure_get KEY_NAME"
        echo "       or: bash scripts/secure_get.sh KEY_NAME"
        exit 0
    fi
    secure_get "$1"
fi
