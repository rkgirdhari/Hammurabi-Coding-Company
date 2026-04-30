#!/usr/bin/env bash
# AUTARCH TEE Attestation — scripts/tee-attest.sh
# M08 — TEE attestation (SGX/SEV)
# STUB MODE: Generates attestation structure but requires real SGX/SEV hardware.
# TODO: Human Validation Required — deploy on SGX-capable hardware (Intel Xeon / AMD EPYC)
#
# Usage:
#   bash scripts/tee-attest.sh --mode sgx
#   bash scripts/tee-attest.sh --mode sev
#   bash scripts/tee-attest.sh --mode check   # Check TEE availability

set -euo pipefail

MODE="${1:-check}"
REPORT_FILE="tee-attestation.json"

echo "AUTARCH TEE Attestation"
echo "Mode: $MODE"

check_tee_availability() {
    echo ""
    echo "Checking TEE hardware availability..."

    # Intel SGX
    if [[ -e "/dev/sgx_enclave" || -e "/dev/sgx/enclave" ]]; then
        echo "  ✓ Intel SGX: AVAILABLE (/dev/sgx_enclave)"
        SGX_AVAILABLE=true
    else
        echo "  ✗ Intel SGX: NOT AVAILABLE"
        SGX_AVAILABLE=false
    fi

    # AMD SEV
    if [[ -e "/dev/sev" ]]; then
        echo "  ✓ AMD SEV: AVAILABLE (/dev/sev)"
        SEV_AVAILABLE=true
    else
        echo "  ✗ AMD SEV: NOT AVAILABLE"
        SEV_AVAILABLE=false
    fi

    # ARM TrustZone (future)
    echo "  - ARM TrustZone: not yet supported"

    if [[ "$SGX_AVAILABLE" != true && "$SEV_AVAILABLE" != true ]]; then
        echo ""
        echo "  STUB MODE ACTIVE: No TEE hardware detected."
        echo "  TODO: Human Validation Required"
        echo "  For SGX: Deploy on Intel Xeon with SGX enabled in BIOS"
        echo "  For SEV: Deploy on AMD EPYC with SME/SEV enabled"
        return 1
    fi
    return 0
}

generate_stub_attestation() {
    local timestamp
    timestamp=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
    local binary_hash
    binary_hash=$(sha256sum ./target/release/accordion-be 2>/dev/null | cut -d' ' -f1 || echo "binary-not-built")

    cat > "$REPORT_FILE" << EOF
{
  "autarch_version": "4.0.0",
  "tee_mode": "STUB",
  "timestamp": "$timestamp",
  "binary_hash": "$binary_hash",
  "enclave_measurement": "TODO_HUMAN_VALIDATION_REQUIRED",
  "platform_report": "STUB - No real TEE hardware detected",
  "quote": null,
  "signature": null,
  "notes": [
    "This is a STUB attestation report.",
    "Real TEE attestation requires Intel SGX or AMD SEV hardware.",
    "Article VII - Process Sovereignty requires hardware attestation for production.",
    "TODO: Deploy on SGX/SEV hardware and replace this stub."
  ]
}
EOF

    echo ""
    echo "STUB attestation report written to: $REPORT_FILE"
    echo "TODO: Human Validation Required — replace with real TEE attestation"
}

case "$MODE" in
    check)
        check_tee_availability || generate_stub_attestation
        ;;
    sgx)
        if check_tee_availability 2>/dev/null; then
            echo "TODO: Human Validation Required"
            echo "Real SGX attestation requires:"
            echo "  1. Intel SGX SDK installed"
            echo "  2. Enclave signed with production key"
            echo "  3. Intel Attestation Service (IAS) or DCAP configured"
            echo "  Command: sgx_sign measure -enclave ./autarch.signed.so -out measurement.txt"
        fi
        generate_stub_attestation
        ;;
    sev)
        if check_tee_availability 2>/dev/null; then
            echo "TODO: Human Validation Required"
            echo "Real SEV attestation requires:"
            echo "  1. AMD SEV firmware"
            echo "  2. sev-tool or sevctl"
            echo "  Command: sevctl export --full sev-cert.p7"
        fi
        generate_stub_attestation
        ;;
    *)
        echo "Unknown mode: $MODE. Use: check, sgx, sev"
        exit 1
        ;;
esac
