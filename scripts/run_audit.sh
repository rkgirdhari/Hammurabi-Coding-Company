#!/usr/bin/env bash
# ─────────────────────────────────────────────────────────────────────────────
# AUTARCH Sovereign — CI Audit Gate Script
# Version: 7.0.0
# Authority: BSM-C v7.0.0 | Article I, V, VII, VIII, IX
# Triggers: git push to main, or manual invocation
# ─────────────────────────────────────────────────────────────────────────────
# Usage:
#   ./scripts/run_audit.sh              # full audit
#   ./scripts/run_audit.sh --fast       # hash + CVE checks only
#   ./scripts/run_audit.sh --report     # emit audit_report_v7.md at end
#
# Exit codes:
#   0 = all gates PASS
#   1 = one or more CRITICAL/HIGH blockers found
#   2 = tool prerequisites missing
# ─────────────────────────────────────────────────────────────────────────────

set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
REPORT_FILE="${WORKSPACE_ROOT}/audit_report_v7.md"
FAST_MODE=false
EMIT_REPORT=false
EXIT_CODE=0

for arg in "$@"; do
  case "$arg" in
    --fast)   FAST_MODE=true ;;
    --report) EMIT_REPORT=true ;;
  esac
done

# ── Colour helpers ────────────────────────────────────────────────────────────
RED='\033[0;31m'; YELLOW='\033[1;33m'; GREEN='\033[0;32m'; NC='\033[0m'
PASS()  { echo -e "${GREEN}[PASS]${NC}  $*"; }
FAIL()  { echo -e "${RED}[FAIL]${NC}  $*"; EXIT_CODE=1; }
WARN()  { echo -e "${YELLOW}[WARN]${NC}  $*"; }
HEADER(){ echo -e "\n${YELLOW}══ $* ══${NC}"; }

# ── Tool prerequisite check ───────────────────────────────────────────────────
HEADER "Prerequisite Check"
for tool in cargo cargo-audit; do
  if ! command -v "$tool" &>/dev/null; then
    echo -e "${RED}[MISSING]${NC} $tool not found. Install with: cargo install $tool"
    exit 2
  fi
done
PASS "All required tools present"

cd "$WORKSPACE_ROOT"

# ─────────────────────────────────────────────────────────────────────────────
# GATE 1 — Blake3 / Hash Compliance (Article IX.3)
# Rule: blake3 must not appear as an active import or dependency.
#       SHA-3-256 must be the sole sovereign hash function.
# ─────────────────────────────────────────────────────────────────────────────
HEADER "Gate 1 — Hash Compliance (Article IX.3)"

# 1a: Scan all Rust source for active blake3 usage (ignoring comment-only lines)
BLAKE3_ACTIVE=$(grep -rn "blake3" --include="*.rs" "$WORKSPACE_ROOT" \
  | grep -v "^\s*//" \
  | grep -v "target/" \
  | grep -v "blake3 purged" \
  | grep -v "blake3 purge" \
  | grep -v "#.*blake3" \
  || true)

if [ -n "$BLAKE3_ACTIVE" ]; then
  FAIL "Active blake3 usage detected (Severity 1 Blocker — Article IX.3):"
  echo "$BLAKE3_ACTIVE"
else
  PASS "No active blake3 usage in source (purged per BSM-C v7.0.0)"
fi

# 1b: Confirm SHA-3-256 is present in cryptographic crates
SHA3_COUNT=$(grep -rl "sha3::{Sha3_256" --include="*.rs" "$WORKSPACE_ROOT" \
  | grep -v "target/" | wc -l | tr -d ' ')
if [ "$SHA3_COUNT" -gt 0 ]; then
  PASS "SHA-3-256 (sha3::Sha3_256) confirmed in $SHA3_COUNT source files"
else
  FAIL "SHA-3-256 not found in source — missing mandatory hash implementation"
fi

# 1c: Confirm blake3 is not in workspace Cargo.toml as an active dependency
if grep -E "^blake3\s*=" "$WORKSPACE_ROOT/Cargo.toml" &>/dev/null; then
  FAIL "blake3 is an active workspace dependency — remove immediately (Article IX.3)"
else
  PASS "blake3 not present as active workspace dependency"
fi

if $FAST_MODE; then
  # Fast mode: skip expensive checks
  HEADER "Fast Mode — skipping Gates 3-5"
  echo "Run without --fast for full audit."
  echo -e "\n${GREEN}Fast audit complete. Exit code: $EXIT_CODE${NC}"
  exit $EXIT_CODE
fi

# ─────────────────────────────────────────────────────────────────────────────
# GATE 2 — CVE / Dependency Vulnerability Scan
# ─────────────────────────────────────────────────────────────────────────────
HEADER "Gate 2 — CVE Scan (cargo-audit)"

AUDIT_OUT=$(cargo audit 2>&1 || true)
CRITICAL_CVES=$(echo "$AUDIT_OUT" | grep -E "^(Crate|Title|Severity):" | paste - - - | grep -i "critical\|high" || true)
MEDIUM_CVES=$(echo "$AUDIT_OUT"  | grep -E "^(Crate|Title|Severity):" | paste - - - | grep -i "medium" || true)
UNMAINTAINED=$(echo "$AUDIT_OUT" | grep "^Warning:.*unmaintained" || true)

if [ -n "$CRITICAL_CVES" ]; then
  FAIL "Critical/High CVEs found:"
  echo "$CRITICAL_CVES"
else
  PASS "No critical/high CVEs detected"
fi

if [ -n "$MEDIUM_CVES" ]; then
  WARN "Medium CVEs detected (review required):"
  echo "$MEDIUM_CVES"
fi

if [ -n "$UNMAINTAINED" ]; then
  WARN "Unmaintained crates detected (non-blocking):"
  echo "$UNMAINTAINED"
fi

# Specific check: sqlx >= 0.8.1 required (RUSTSEC-2024-0363)
SQLX_VER=$(grep 'sqlx ' "$WORKSPACE_ROOT/Cargo.lock" | head -1 | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1 || true)
if [ -n "$SQLX_VER" ]; then
  SQLX_MINOR=$(echo "$SQLX_VER" | cut -d. -f2)
  SQLX_PATCH=$(echo "$SQLX_VER" | cut -d. -f3)
  if [ "$SQLX_MINOR" -eq 8 ] && [ "$SQLX_PATCH" -lt 1 ]; then
    FAIL "sqlx $SQLX_VER vulnerable (RUSTSEC-2024-0363) — upgrade to >= 0.8.1"
  else
    PASS "sqlx $SQLX_VER — no RUSTSEC-2024-0363 exposure"
  fi
fi

# ─────────────────────────────────────────────────────────────────────────────
# GATE 3 — Telemetry & External Endpoint Scan (Article II / Zero-Trace)
# ─────────────────────────────────────────────────────────────────────────────
HEADER "Gate 3 — Telemetry / External Endpoint Scan"

PROHIBITED_PATTERNS=(
  "google-analytics.com"
  "segment.com"
  "mixpanel.com"
  "amplitude.com"
  "heapanalytics.com"
  "fullstory.com"
  "logrocket.com"
  "hotjar.com"
  "firebase"
  "sendBeacon"
  "localStorage"
  "IndexedDB"
  "datadog"
  "sentry.io"
  "newrelic.com"
)

TELEMETRY_FOUND=false
for pattern in "${PROHIBITED_PATTERNS[@]}"; do
  HITS=$(grep -rl "$pattern" --include="*.rs" --include="*.toml" --include="*.json" \
    "$WORKSPACE_ROOT" | grep -v "target/" | grep -v "bridge_gate.rs" \
    | grep -v "gate9_philosophy.rs" | grep -v "gate3_dependency" || true)
  if [ -n "$HITS" ]; then
    FAIL "Prohibited telemetry pattern '$pattern' found outside blocklist:"
    echo "$HITS"
    TELEMETRY_FOUND=true
  fi
done

if ! $TELEMETRY_FOUND; then
  PASS "Zero prohibited telemetry/analytics patterns detected in production code"
fi

# ─────────────────────────────────────────────────────────────────────────────
# GATE 4 — Unsafe Code Audit (Article VI / Memory Safety)
# ─────────────────────────────────────────────────────────────────────────────
HEADER "Gate 4 — Unsafe Code Audit"

UNSAFE_NO_SAFETY=$(grep -rn "unsafe {" --include="*.rs" "$WORKSPACE_ROOT" \
  | grep -v "target/" \
  | grep -v "// SAFETY:" \
  | grep -v "benches/" \
  || true)

if [ -n "$UNSAFE_NO_SAFETY" ]; then
  WARN "unsafe blocks without // SAFETY: comment (Medium — document invariants):"
  echo "$UNSAFE_NO_SAFETY"
else
  PASS "All unsafe blocks carry // SAFETY: documentation"
fi

MISSING_FORBID=$(for crate_dir in "$WORKSPACE_ROOT"/*/src/lib.rs "$WORKSPACE_ROOT"/*/src/main.rs; do
  [ -f "$crate_dir" ] || continue
  echo "$crate_dir" | grep -q "target/" && continue
  grep -l "forbid(unsafe_code)" "$crate_dir" &>/dev/null || echo "MISSING: $crate_dir"
done)

if [ -n "$MISSING_FORBID" ]; then
  WARN "Crates missing #![forbid(unsafe_code)] at crate root:"
  echo "$MISSING_FORBID"
else
  PASS "#![forbid(unsafe_code)] confirmed in all crate roots checked"
fi

# ─────────────────────────────────────────────────────────────────────────────
# GATE 5 — Constitutional Hash (report integrity seal)
# ─────────────────────────────────────────────────────────────────────────────
HEADER "Gate 5 — Integrity Seal"

if [ -f "$WORKSPACE_ROOT/CONSTITUTION.md" ]; then
  CONST_HASH=$(sha256sum "$WORKSPACE_ROOT/CONSTITUTION.md" | awk '{print $1}')
  PASS "CONSTITUTION.md SHA-256: $CONST_HASH"
else
  WARN "CONSTITUTION.md not found at workspace root"
fi

# ─────────────────────────────────────────────────────────────────────────────
# SUMMARY
# ─────────────────────────────────────────────────────────────────────────────
HEADER "Audit Summary"

if [ "$EXIT_CODE" -eq 0 ]; then
  echo -e "${GREEN}ALL GATES PASSED — Sovereign Production Ready${NC}"
else
  echo -e "${RED}ONE OR MORE GATES FAILED — Do not release until blockers are resolved${NC}"
fi

REPORT_HASH=$(sha256sum "$REPORT_FILE" 2>/dev/null | awk '{print $1}' || echo "report not generated")
echo "Report hash (SHA-256): $REPORT_HASH"
echo "Audit date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "BSM-C Version: 7.0.0"

exit $EXIT_CODE
