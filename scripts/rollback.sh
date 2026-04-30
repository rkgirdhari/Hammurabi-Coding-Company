#!/usr/bin/env bash
# AUTARCH Rollback Script — scripts/rollback.sh
# Step 14 — Release + Rollback
# Article IX.3 — A rollback mechanism shall exist for every release.
#
# Usage: bash scripts/rollback.sh --to v4.0.0
# Verifies signature of target tag → checks out → rebuilds

set -euo pipefail

RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'; NC='\033[0m'

TARGET_TAG=""
DRY_RUN=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --to=*) TARGET_TAG="${1#*=}" ;;
        --dry-run) DRY_RUN=true ;;
        *) shift; continue ;;
    esac
    shift
done

if [[ -z "$TARGET_TAG" ]]; then
    echo "Usage: $0 --to=v4.0.0 [--dry-run]"
    echo ""
    echo "Available tags:"
    git tag --list 'v*' | sort -V | tail -10
    exit 1
fi

echo -e "${YELLOW}AUTARCH Rollback to ${TARGET_TAG}${NC}"
[[ "$DRY_RUN" == true ]] && echo -e "${YELLOW}DRY RUN${NC}"

# Verify the target tag exists
if ! git rev-parse "$TARGET_TAG" &>/dev/null; then
    echo -e "${RED}Tag '${TARGET_TAG}' not found.${NC}"
    exit 1
fi

# Verify PGP signature of tag if available
echo "Verifying tag signature..."
if git tag -v "$TARGET_TAG" 2>/dev/null; then
    echo -e "${GREEN}  ✓ Tag signature valid${NC}"
else
    echo -e "${YELLOW}  ⚠ Tag not PGP-signed or key not available${NC}"
    echo "    TODO: Human Validation Required — verify integrity out-of-band"
    read -rp "    Proceed without signature verification? [y/N] " confirm
    [[ "$confirm" =~ ^[Yy]$ ]] || exit 1
fi

# Check current state
if [[ -n "$(git status --porcelain)" ]]; then
    echo -e "${RED}Working directory not clean. Commit or stash changes before rollback.${NC}"
    exit 1
fi

if [[ "$DRY_RUN" != true ]]; then
    echo "Checking out ${TARGET_TAG}..."
    git checkout "$TARGET_TAG"

    echo "Rebuilding..."
    cargo build --all --release

    echo -e "${GREEN}Rollback to ${TARGET_TAG} complete.${NC}"
    echo "  To return to development: git checkout main"
else
    echo -e "${GREEN}Dry run complete. Would roll back to ${TARGET_TAG}.${NC}"
fi
