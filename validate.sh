#!/usr/bin/env bash
# AUTARCH Validation Pipeline — Local Runner
# Mirrors the CI pipeline for pre-commit validation.
# Usage: bash validate.sh [--fast] [--path PATH]

set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

FAST=false
PATH_ARG="./"

for arg in "$@"; do
  case $arg in
    --fast) FAST=true ;;
    --path=*) PATH_ARG="${arg#*=}" ;;
  esac
done

echo -e "${CYAN}"
echo "╔══════════════════════════════════════════╗"
echo "║   AUTARCH Validation Pipeline v4.0       ║"
echo "║   Zero-Trace · Nine Gates · Sovereign    ║"
echo "╚══════════════════════════════════════════╝"
echo -e "${NC}"

PASS=0
FAIL=0

run_step() {
  local name="$1"
  local cmd="$2"
  echo -e "${YELLOW}▶ ${name}${NC}"
  if eval "$cmd"; then
    echo -e "${GREEN}  ✓ ${name} passed${NC}\n"
    PASS=$((PASS + 1))
  else
    echo -e "${RED}  ✗ ${name} FAILED${NC}\n"
    FAIL=$((FAIL + 1))
    if [ "$FAST" = true ]; then
      echo -e "${RED}Fast mode: aborting on first failure.${NC}"
      exit 1
    fi
  fi
}

# Step 1: Format check
run_step "cargo fmt" "cargo fmt --all -- --check"

# Step 2: Build
run_step "cargo build" "cargo build --all 2>&1"

# Step 3: Dependency audit
run_step "cargo deny check" "cargo deny check 2>&1"

# Step 4: Clippy
run_step "cargo clippy" "cargo clippy --all-targets -- -D warnings 2>&1"

# Step 5: Tests
run_step "cargo test" "cargo test --all 2>&1"

# Step 6: Nine Gates
run_step "crucible validate (Nine Gates)" "cargo run --bin crucible -- validate ${PATH_ARG} 2>&1"

# Step 7: Gate 9 — Philosophy / Zero-Trace
run_step "Gate 9: Zero-Trace audit" "cargo run --bin crucible -- gate 9 ${PATH_ARG} 2>&1"

echo -e "${CYAN}══════════════════════════════════════${NC}"
echo -e "  ${GREEN}Passed:${NC} ${PASS}  ${RED}Failed:${NC} ${FAIL}"

if [ "$FAIL" -eq 0 ]; then
  echo -e "\n${GREEN}All validation steps passed.${NC}"
  echo -e "${GREEN}Sovereignty confirmed. Zero-Trace compliant.${NC}\n"
  exit 0
else
  echo -e "\n${RED}${FAIL} step(s) failed. Resolve violations before committing.${NC}\n"
  exit 1
fi
