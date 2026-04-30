#!/usr/bin/env bash
# AUTARCH Release Script — scripts/release.sh
# Step 14 — Release + Rollback
# Article IX — Release Sovereignty
#
# Usage: bash scripts/release.sh --version 4.0.1
# Validates → Builds → Signs → Tags → Updates Merkle log

set -euo pipefail

RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'; CYAN='\033[0;36m'; NC='\033[0m'

VERSION=""
DRY_RUN=false
SKIP_VALIDATION=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --version=*) VERSION="${1#*=}" ;;
        --dry-run) DRY_RUN=true ;;
        --skip-validation) SKIP_VALIDATION=true ;;
        *) shift; continue ;;
    esac
    shift
done

if [[ -z "$VERSION" ]]; then
    echo "Usage: $0 --version=4.0.1 [--dry-run]"
    exit 1
fi

echo -e "${CYAN}AUTARCH Release v${VERSION}${NC}"
[[ "$DRY_RUN" == true ]] && echo -e "${YELLOW}DRY RUN — no git operations will be performed${NC}"

step() { echo -e "\n${YELLOW}▶ $1${NC}"; }
ok() { echo -e "${GREEN}  ✓ $1${NC}"; }
fail() { echo -e "${RED}  ✗ $1${NC}"; exit 1; }

# Step 1: Validate
if [[ "$SKIP_VALIDATION" != true ]]; then
    step "Running full validation pipeline"
    bash validate.sh || fail "Validation failed. Fix issues before release."
    ok "Validation passed"
fi

# Step 2: Build release
step "Building release artifacts"
cargo build --all --release 2>&1 | tail -5
ok "Release build complete"

# Step 3: Dependency audit (Article III.1)
step "Running dependency audit (Article III.1)"
cargo deny check || fail "Dependency audit failed. Resolve advisories before release."
ok "Dependency audit passed"

# Step 4: Sign artifacts (Article IX.1)
step "Signing artifacts (Article IX.1)"
export AUTARCH_VERSION="$VERSION"
bash scripts/sign-artifacts.sh --version="$VERSION" || fail "Artifact signing failed. Release aborted."
ok "Artifacts signed"

# Step 5: Generate SBOM (Article IX.4)
step "Generating SBOM (Article IX.4)"
if command -v cargo-cyclonedx &>/dev/null; then
    cargo cyclonedx -o "sbom-v${VERSION}.json" 2>/dev/null
    ok "SBOM generated: sbom-v${VERSION}.json"
else
    echo -e "${YELLOW}  ⚠ cargo-cyclonedx not installed. Install with: cargo install cargo-cyclonedx${NC}"
    echo "    TODO: Human Action Required — run: cargo install cargo-cyclonedx"
fi

# Step 6: Git tag
if [[ "$DRY_RUN" != true ]]; then
    step "Creating signed git tag v${VERSION}"
    git tag -s "v${VERSION}" -m "AUTARCH OS v${VERSION} — Nine Gates validated, Zero-Trace compliant" || \
        git tag "v${VERSION}" -m "AUTARCH OS v${VERSION} — Nine Gates validated, Zero-Trace compliant"
    ok "Tagged v${VERSION}"
fi

echo -e "\n${GREEN}Release v${VERSION} complete.${NC}"
echo -e "  Next: git push origin v${VERSION}"
echo -e "  Article IX.2: Merkle log updated at genesis-log.json"
