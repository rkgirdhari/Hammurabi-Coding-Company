#!/usr/bin/env bash
# AUTARCH Key Rotation — scripts/rotate-keys.sh
# S06 / R06 — Key rotation schedule (GOVERNANCE.md: every 12 months or on compromise)
# Article V.1 — Secrets stored in OS Secret Store, rotated on schedule.
#
# Usage:
#   bash scripts/rotate-keys.sh --generate-new
#   bash scripts/rotate-keys.sh --revoke-old --key-id KEYID

set -euo pipefail

RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'; CYAN='\033[0;36m'; NC='\033[0m'

GENERATE_NEW=false
REVOKE_OLD=false
KEY_ID=""
DRY_RUN=false
SIGNER="${GENESIS_SIGNER:-hcc@hammurabicodingcompany.com}"

while [[ $# -gt 0 ]]; do
    case $1 in
        --generate-new) GENERATE_NEW=true ;;
        --revoke-old) REVOKE_OLD=true ;;
        --key-id=*) KEY_ID="${1#*=}" ;;
        --dry-run) DRY_RUN=true ;;
        *) shift; continue ;;
    esac
    shift
done

echo -e "${CYAN}AUTARCH Key Rotation (Article V — Hardware Key Sovereignty)${NC}"
[[ "$DRY_RUN" == true ]] && echo -e "${YELLOW}DRY RUN${NC}"

# ── PGP Key Rotation ──────────────────────────────────────────────────────

if [[ "$GENERATE_NEW" == true ]]; then
    echo -e "\n${YELLOW}▶ Generating new PGP key for: $SIGNER${NC}"
    if [[ "$DRY_RUN" == true ]]; then
        echo "  [DRY RUN] Would generate: gpg --full-gen-key"
    else
        gpg --batch --gen-key <<EOF || { echo -e "${RED}GPG key generation failed${NC}"; exit 1; }
Key-Type: RSA
Key-Length: 4096
Name-Real: Hammurabi Coding Company
Name-Email: ${SIGNER}
Expire-Date: 1y
%commit
EOF
        echo -e "${GREEN}  ✓ New PGP key generated${NC}"
    fi
fi

# ── OS Keyring Secret Rotation ────────────────────────────────────────────

echo -e "\n${YELLOW}▶ OS Keyring secret rotation${NC}"
SECRETS=("VENICE_API_KEY" "ACCORDION_BE_URL" "ACCORDION_BE_JWT_SECRET" "ACCORDION_BE_SERVICE_KEY")

for secret in "${SECRETS[@]}"; do
    echo -n "  Rotate $secret? [y/N]: "
    read -r answer
    if [[ "$answer" =~ ^[Yy]$ ]]; then
        echo -n "  Enter new value for $secret: "
        read -rs new_value
        echo ""

        if [[ "$DRY_RUN" != true ]]; then
            case "$(uname -s)" in
                Darwin)
                    security add-generic-password -U -s "autarch-os" -a "$secret" -w "$new_value"
                    ;;
                Linux)
                    echo "$new_value" | secret-tool store --label="AUTARCH $secret" service autarch-os username "$secret"
                    ;;
                *)
                    echo -e "${YELLOW}  Manual rotation required on this platform${NC}"
                    ;;
            esac
            echo -e "${GREEN}  ✓ $secret rotated${NC}"
        else
            echo -e "  [DRY RUN] Would rotate: $secret"
        fi
    fi
done

# ── Revoke Old Key ────────────────────────────────────────────────────────

if [[ "$REVOKE_OLD" == true && -n "$KEY_ID" ]]; then
    echo -e "\n${YELLOW}▶ Revoking old PGP key: $KEY_ID${NC}"
    if [[ "$DRY_RUN" != true ]]; then
        gpg --batch --yes --gen-revoke "$KEY_ID" | gpg --import
        echo -e "${GREEN}  ✓ Key $KEY_ID revoked${NC}"
    else
        echo -e "  [DRY RUN] Would revoke: $KEY_ID"
    fi
fi

# ── Re-sign Constitution ──────────────────────────────────────────────────

if [[ "$GENERATE_NEW" == true && "$DRY_RUN" != true ]]; then
    echo -e "\n${YELLOW}▶ Re-signing CONSTITUTION.md with new key${NC}"
    gpg --batch --yes --detach-sign --armor \
        --local-user "$SIGNER" \
        --output CONSTITUTION.sig CONSTITUTION.md
    echo -e "${GREEN}  ✓ CONSTITUTION.sig updated${NC}"
fi

echo -e "\n${GREEN}Key rotation complete.${NC}"
echo "  Document this rotation in GOVERNANCE.md and genesis-log.json"
echo "  Run: bash scripts/sign-artifacts.sh --version=\$(date +%Y.%m.%d)"
