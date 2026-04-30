#!/usr/bin/env bash
# AUTARCH Artifact Signing — scripts/sign-artifacts.sh
# Step 9 — CI/CD + SBOM + Merkle Log
# Article IX.1 — every release artifact shall be PGP-signed.
#
# Usage: bash scripts/sign-artifacts.sh [--version VERSION] [--artifacts-dir DIR]

set -euo pipefail

VERSION="${AUTARCH_VERSION:-4.0.0}"
ARTIFACTS_DIR="${ARTIFACTS_DIR:-./target/release}"
SIGNER="${GENESIS_SIGNER:-hcc@hammurabicodingcompany.com}"
MERKLE_LOG="${MERKLE_LOG:-genesis-log.json}"

GREEN='\033[0;32m'; YELLOW='\033[1;33m'; RED='\033[0;31m'; NC='\033[0m'

echo -e "${YELLOW}AUTARCH Genesis — Signing artifacts (Article IX.1)${NC}"

# Parse args
while [[ $# -gt 0 ]]; do
    case $1 in
        --version=*) VERSION="${1#*=}" ;;
        --artifacts-dir=*) ARTIFACTS_DIR="${1#*=}" ;;
        *) shift ;;
    esac
    shift
done

BINARIES=("accordion-be" "crucible" "bsm-c" "genesis" "monitor")
SIGNED=0
FAILED=0
FOUND=0

for binary in "${BINARIES[@]}"; do
    artifact="${ARTIFACTS_DIR}/${binary}"
    if [[ -f "$artifact" ]]; then
        FOUND=$((FOUND + 1))
        echo -n "  Signing ${binary}... "
        if cargo run --bin genesis -- sign "$artifact" --key "$SIGNER" --version "$VERSION" --log "$MERKLE_LOG"; then
            echo -e "${GREEN}✓${NC}"
            SIGNED=$((SIGNED + 1))
        else
            echo -e "${RED}✗ signing failed${NC}"
            FAILED=$((FAILED + 1))
        fi
    else
        echo -e "${YELLOW}  Skipping ${binary}: artifact not found at ${artifact}${NC}"
    fi
done

echo ""
echo -e "Signed: ${GREEN}${SIGNED}${NC}  Failed/Skipped: ${YELLOW}${FAILED}${NC}"

if [[ "$FOUND" -eq 0 ]]; then
    echo -e "${RED}No release artifacts were found in ${ARTIFACTS_DIR}.${NC}"
    exit 1
fi

if [[ "$FAILED" -gt 0 ]]; then
    echo -e "${RED}Artifact signing failed. Release sovereignty not satisfied.${NC}"
    exit 1
fi

echo -e "Merkle root: $(cargo run --bin genesis -- root --log "$MERKLE_LOG")"
