#!/usr/bin/env bash
# AUTARCH Merkle Log Update — scripts/update-merkle.sh
# Step 9 — CI/CD + SBOM + Merkle Log
# Article IX.2 — release hashes recorded in Merkle audit log.
#
# Usage: bash scripts/update-merkle.sh --artifact PATH --version VERSION

set -euo pipefail

ARTIFACT=""
VERSION="${AUTARCH_VERSION:-4.0.0}"
MERKLE_LOG="${MERKLE_LOG:-genesis-log.json}"

while [[ $# -gt 0 ]]; do
    case $1 in
        --artifact=*) ARTIFACT="${1#*=}" ;;
        --version=*) VERSION="${1#*=}" ;;
        *) shift; continue ;;
    esac
    shift
done

if [[ -z "$ARTIFACT" ]]; then
    echo "Usage: $0 --artifact=PATH [--version=VERSION]"
    exit 1
fi

SHA256=$(sha256sum "$ARTIFACT" | cut -d' ' -f1)
echo "Artifact: $ARTIFACT"
echo "SHA-256:  $SHA256"
echo "Version:  $VERSION"

cargo run --bin genesis -- sign "$ARTIFACT" --version "$VERSION" --log "$MERKLE_LOG"
echo "Merkle root: $(cargo run --bin genesis -- root --log "$MERKLE_LOG")"
