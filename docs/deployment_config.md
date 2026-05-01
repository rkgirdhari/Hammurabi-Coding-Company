# AUTARCH Sovereign — Production Deployment Configuration

**Document:** `docs/deployment_config.md`  
**Version:** BSM-C v7.0.0  
**Genesis Seal:** v1.4 — `DE8593075E09B7B42B096E513BD27E5CB95798F3FF500F9EF2B97B40EC611BBC`  
**Maintained by:** Hammurabi Coding Company — <hcc@hammurabicodingcompany.com>  
**Classification:** Production Operations — Internal  
**Pilot Sites:** Sam Davey Elementary (K–5) · Bolton Refuge House (Eau Claire, WI)

> **Zero-Trace Mandate:** Every node is offline-first. No external network calls, no telemetry,
> no persistent session artifacts. `ZERO_TRACE_MODE=true` is non-negotiable in production.

---

## Table of Contents

1. [Hardware Requirements](#1-hardware-requirements)
2. [Node Setup Checklist](#2-node-setup-checklist)
3. [Build Commands](#3-build-commands)
4. [Genesis Hash Verification](#4-genesis-hash-verification)
5. [Network Configuration](#5-network-configuration)
6. [Krypt.DB Initialization](#6-kryptdb-initialization)
7. [Nine Gates Pre-flight Checklist](#7-nine-gates-pre-flight-checklist)
8. [Rollback Procedure](#8-rollback-procedure)
9. [Eau Claire Pilot Configuration](#9-eau-claire-pilot-configuration)
10. [CI/CD Pipeline](#10-cicd-pipeline)

---

## 1. Hardware Requirements

### 1.1 Baseline — ThinkPad T440s (Eau Claire Pilot Target)

| Component | Minimum (T440s Baseline) | Recommended (Inference Node) |
|:---|:---|:---|
| CPU | Intel Core i5-4300U (2C/4T, 1.9 GHz) | Intel Core i7-4600U (2C/4T, 2.1 GHz) |
| RAM | 8 GB DDR3L-1600 | 16 GB DDR3L-1600 (max for T440s) |
| Storage | 128 GB SSD (SATA) | 256 GB SSD — Samsung 860 EVO or equivalent |
| Display | 1366×768 | 1920×1080 IPS (T440s FHD upgrade) |
| Architecture | x86_64 | x86_64 |
| TPM | TPM 1.2 (present; limited) | TPM 2.0 via firmware upgrade (recommended) |
| NIC | Intel 7260 (disabled in airgap config) | Same — firewall rules enforce offline |
| OS | Windows 10 LTSC 2021 or Ubuntu 22.04 LTS | Ubuntu 22.04 LTS (preferred for eBPF monitor) |

### 1.2 qwen-2.5-coder-32b Inference Requirements

The Venice AI bridge routes inference requests to a **local DIEM gateway** — the model does **not**
run on the T440s itself. The T440s acts as a thin client to a designated inference server on the
local LAN segment.

| Component | Inference Server Minimum | Notes |
|:---|:---|:---|
| CPU | 16-core x86_64 (e.g., Ryzen 9 5950X) | AVX2 required for llama.cpp |
| RAM | 64 GB DDR4 | qwen-2.5-coder-32b Q4_K_M ≈ 20 GB |
| GPU (optional) | NVIDIA RTX 3090 / 4090 | CUDA 12.x; llama.cpp CUDA offload |
| Storage | 1 TB NVMe SSD | Model weights + workspace |
| OS | Ubuntu 22.04 LTS | CUDA + eBPF support |

> **Airgap note:** The inference server must reside on the same **isolated LAN segment** as all
> pilot nodes. It must have no internet connectivity. Model weights are pre-loaded from offline
> media during site setup.

---

## 2. Node Setup Checklist

Execute steps in order. Do not skip. Each step has a verification command.

### Phase 0 — OS Preparation

#### Windows (T440s — LTSC 2021)

```powershell
# 0-W1: Disable Windows Update, Telemetry, and all phone-home services
Set-Service -Name wuauserv -StartupType Disabled
Stop-Service -Name wuauserv -Force
reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection" /v AllowTelemetry /t REG_DWORD /d 0 /f
reg add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection" /v AllowTelemetry /t REG_DWORD /d 0 /f

# 0-W2: Disable Connected User Experiences and Telemetry service
Set-Service -Name DiagTrack -StartupType Disabled
Stop-Service -Name DiagTrack -Force

# 0-W3: Set hostname (use site code: SAM-DAVEY-01 or BOLTON-01)
Rename-Computer -NewName "SAM-DAVEY-01" -Force

# 0-W4: Verify no internet routes (airgap check)
Test-NetConnection -ComputerName 8.8.8.8 -Port 443 -WarningAction SilentlyContinue
# Expected: TcpTestSucceeded: False
```

#### Linux (Ubuntu 22.04 LTS)

```bash
# 0-L1: Update and harden
sudo apt-get update && sudo apt-get upgrade -y
sudo apt-get install -y build-essential curl git pkg-config libssl-dev

# 0-L2: Disable automatic updates and telemetry
sudo systemctl disable --now apt-daily.service apt-daily-upgrade.service
sudo systemctl disable --now apport.service

# 0-L3: Set hostname
sudo hostnamectl set-hostname sam-davey-01

# 0-L4: Verify airgap
curl --connect-timeout 3 https://google.com 2>&1 | grep -q "timed out" && echo "AIRGAP OK" || echo "WARN: network reachable"
```

---

### Phase 1 — Rust Toolchain Installation

#### Windows

```powershell
# 1-W1: Install rustup with GNU target (MinGW backend — no MSVC runtime dependency)
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
Invoke-WebRequest -Uri https://win.rustup.rs/x86_64 -OutFile rustup-init.exe
# AIRGAP: copy rustup-init.exe from offline media instead
.\rustup-init.exe --default-toolchain stable-x86_64-pc-windows-gnu --no-modify-path -y

# 1-W2: Add GNU target and required components
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
rustup target add x86_64-pc-windows-gnu
rustup component add rustfmt clippy llvm-tools-preview

# 1-W3: Install MinGW-w64 GCC (required for GNU linker)
# On LTSC: use winget or copy from offline media
winget install --id GnuWin32.Make -e --silent  # or install MinGW-w64 manually

# 1-W4: Set CARGO_TARGET_DIR to avoid workspace-root clutter
[System.Environment]::SetEnvironmentVariable("CARGO_TARGET_DIR", "C:\autarch-target", "Machine")
$env:CARGO_TARGET_DIR = "C:\autarch-target"

# 1-W5: Verify
rustc --version   # Expected: rustc 1.xx.x (... x86_64-pc-windows-gnu)
cargo --version
```

#### Linux

```bash
# 1-L1: Install rustup (from offline media in airgap environment)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- \
  --default-toolchain stable \
  --profile minimal \
  -y

source "$HOME/.cargo/env"

# 1-L2: Add components
rustup component add rustfmt clippy llvm-tools-preview

# 1-L3: Set CARGO_TARGET_DIR
echo 'export CARGO_TARGET_DIR=/opt/autarch-target' >> ~/.bashrc
export CARGO_TARGET_DIR=/opt/autarch-target
mkdir -p /opt/autarch-target

# 1-L4: Verify
rustc --version && cargo --version
```

---

### Phase 2 — Clone and Build

```powershell
# Windows — run from PowerShell as deployment user (not Administrator)
# 2-1: Clone from offline git bundle or internal mirror
git clone \\AUTARCH-MIRROR\autarch-sovereign "D:\AUTARCH Sovereign"
# OR: git clone git@internal.lan:autarch-sovereign.git "D:\AUTARCH Sovereign"

Set-Location "D:\AUTARCH Sovereign"

# 2-2: Set environment (see Section 3 for full env setup)
. scripts\autarch-env.ps1

# 2-3: Build release (see Section 3 for exact commands)
cargo build --all --release
```

---

### Phase 3 — Genesis Hash Verification

```powershell
# 3-1: Verify the v1.4 Genesis Seal before any deployment (see Section 4)
cargo run --bin genesis -- verify docs/test-run-v1.4.log
# Expected: SEAL VALID — DE8593075E09B7B42B096E513BD27E5CB95798F3FF500F9EF2B97B40EC611BBC
```

---

### Phase 4 — Krypt.DB Initialization

```powershell
# 4-1: Initialize encrypted vault (see Section 6 for full procedure)
cargo run --bin krypt-db -- init --path C:\autarch-data\krypt.db
# Prompts for vault master password — use site-specific passphrase from sealed envelope
```

---

### Phase 5 — SDBP Daemon Start

```powershell
# 5-1: Start the SDBP blind auction daemon (local IPC only)
cargo run --bin sdbp -- daemon --ipc-path \\.\pipe\autarch-sdbp
# Linux: cargo run --bin sdbp -- daemon --ipc-path /run/autarch/sdbp.sock
```

---

### Phase 6 — Nine Gates Pre-flight

```powershell
# 6-1: Run all nine gates — must be ALL GREEN before going live
cargo run --bin crucible -- validate .
# Expected: All 9 gates PASS. Zero violations at Critical or High severity.
```

---

## 3. Build Commands

### 3.1 Environment Setup (Windows — PowerShell)

```powershell
# Set all required environment variables for a production build
$env:CARGO_TARGET_DIR          = "C:\autarch-target"
$env:RUSTUP_TOOLCHAIN          = "stable-x86_64-pc-windows-gnu"
$env:ZERO_TRACE_MODE           = "true"
$env:AUTARCH_BUILD_TARGET      = "local"
$env:BSM_C_MODEL               = "qwen-2.5-coder-32b"
$env:BSM_C_INTENT_MODEL        = "llama-3.3-70b"
$env:CARGO_TERM_COLOR          = "always"
$env:RUST_BACKTRACE            = "1"

# Load secrets from OS keyring (never from .env in production)
# Secrets are stored via: scripts\rotate-keys.sh --generate-new
# $env:VENICE_API_KEY is read by the Venice bridge at runtime from the OS Secret Store
```

### 3.2 GNU Toolchain Configuration

The workspace uses the GNU toolchain to avoid MSVC runtime dependencies. The linker configuration
is in `.cargo/config.toml`. For the MSVC target (development only), LLD is used as a drop-in:

```toml
# .cargo/config.toml (already present in workspace)
[target.x86_64-pc-windows-msvc]
linker = "lld-link"
```

For production deployments targeting the GNU toolchain:

```powershell
# Confirm the active toolchain resolves to GNU
rustup show active-toolchain
# Expected: stable-x86_64-pc-windows-gnu (...)

# Install the GNU toolchain if not already active
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
```

### 3.3 Full Production Build

```powershell
# From "D:\AUTARCH Sovereign"

# Step 1: Format check (Article IV.3 — enforced in CI)
cargo fmt --all -- --check

# Step 2: Clippy — deny all warnings (Article IV.2)
cargo clippy --all-targets -- -D warnings

# Step 3: Full workspace build (release profile)
cargo build --all --release
# Artifacts land in: C:\autarch-target\release\

# Step 4: Full test suite — must reach 534 passing (Genesis Seal v1.4)
cargo test --all
# Expected: test result: ok. 534 passed; 0 failed

# Step 5: Dependency audit (Article III.1)
cargo install cargo-deny --quiet
cargo deny check

# Step 6: Security audit
cargo install cargo-audit --quiet
cargo audit

# Step 7: Nine Gates validation (Article IV.1)
cargo run --bin crucible -- validate .

# Step 8: SBOM generation (Article IX.4)
cargo install cargo-cyclonedx --quiet
cargo cyclonedx -o "sbom-v$(Get-Date -Format 'yyyy.MM.dd').json"
```

### 3.4 Targeted Crate Builds (for incremental deployment)

```powershell
# Build only the components needed for a given node role

# Core runtime (always required)
cargo build -p autarch-core -p krypt-db -p accordion-be --release

# SDBP daemon (required on any node participating in local auctions)
cargo build -p sdbp --release

# Crucible validator (required for pre-flight on every node)
cargo build -p crucible --release

# Genesis sealer (required only on the designated signing node)
cargo build -p genesis --release

# Monitor daemon (required for Zero-Trace enforcement on Linux with CAP_BPF)
cargo build -p monitor --release
```

### 3.5 Linux Cross-Compilation (from Windows build host)

```powershell
# Add Linux target to Windows toolchain
rustup target add x86_64-unknown-linux-gnu

# Build for Linux (requires MinGW cross-linker or Docker)
# Preferred: use Dockerfile.firstflight for hermetic Linux builds
docker build -f Dockerfile.firstflight -t autarch-linux-build .
docker run --rm -v "${PWD}:/workspace" autarch-linux-build cargo build --all --release
```

---

## 4. Genesis Hash Verification

### 4.1 What the Genesis Seal Is

The Genesis Seal is a **SHA3-256 hash of the full test-run log** (`docs/test-run-v1.4.log`).
It cryptographically certifies that 538 tests passed — zero failures — at the time of sealing.
Any modification to the test log, the test suite, or the workspace invalidates the seal.

**Genesis Seal v1.4:**

| Field | Value |
|:---|:---|
| Algorithm | SHA3-256 (NIST FIPS 202) |
| Source file | `docs/test-run-v1.4.log` |
| Seal hash | `DE8593075E09B7B42B096E513BD27E5CB95798F3FF500F9EF2B97B40EC611BBC` |
| Tests passed | 534 (workspace) / 323 (core 7 crates) |
| Failures | 0 |
| Build | ARBITER (#1) + CIPHER (#18) + KILN (#11) wired |

### 4.2 Reproducing the Seal

```powershell
# Method 1: Via the genesis binary (canonical — uses ML-DSA-65 + SHA3-256 pipeline)
cargo run --bin genesis -- seal docs/test-run-v1.4.log
# Expected output: DE8593075E09B7B42B096E513BD27E5CB95798F3FF500F9EF2B97B40EC611BBC

# Method 2: Direct SHA3-256 hash of the log file (independent verification)
# PowerShell (using Python for SHA3-256 — PowerShell Get-FileHash does not support SHA3)
python -c "
import hashlib, sys
with open('docs/test-run-v1.4.log', 'rb') as f:
    data = f.read()
h = hashlib.sha3_256(data).hexdigest().upper()
expected = 'DE8593075E09B7B42B096E513BD27E5CB95798F3FF500F9EF2B97B40EC611BBC'
print('SEAL VALID' if h == expected else 'SEAL INVALID')
print(f'Got:      {h}')
print(f'Expected: {expected}')
"

# Method 3: Linux (sha3sum from libdigest-sha3-perl or rhash)
rhash --sha3-256 docs/test-run-v1.4.log
# OR
python3 -c "
import hashlib
with open('docs/test-run-v1.4.log','rb') as f: data=f.read()
print(hashlib.sha3_256(data).hexdigest().upper())
"
```

### 4.3 Verifying the Merkle Log

The Genesis Merkle log (`genesis-log.json`) maintains a tamper-evident chain of all signed
artifacts. Verify the Merkle root after every build:

```powershell
# Verify Merkle root matches the last signed entry
cargo run --bin genesis -- root
# Compare output against the value recorded in docs/genesis_hash.md

# Verify a specific artifact against the Merkle log
cargo run --bin genesis -- verify target/release/autarch-ide.exe
```

### 4.4 Re-running Tests to Re-validate the Seal

Before promoting a patch release, re-run the full suite and regenerate the seal. Do not overwrite the canonical v1.4 evidence until the candidate run completes successfully.

```powershell
# Run the full workspace suite and capture output
cargo test --all 2>&1 | Tee-Object -FilePath "docs/test-run-candidate.log"

# Generate new seal
cargo run --bin genesis -- seal docs/test-run-candidate.log

# Update genesis_hash.md with the new seal value, version, and test count
```

### 4.5 Prior Seals (Audit Trail)

| Version | Hash | Tests | Notes |
|:---|:---|:---:|:---|
| v1.4 (current) | `DE8593075E09B7B42B096E513BD27E5CB95798F3FF500F9EF2B97B40EC611BBC` | 534 | ARBITER + CIPHER + KILN |
| v1.3 | `A99F931C4A488EFC9E4CCF5C7BEEA65AF2CCC8671E6BA9416CBD4D19BA8FDECC` | 514 | HERALD wired |
| v1.2 | `21A8226281816C360D622426FA9843ED3C814650626547045FDFE7EC7733C647` | 504 | SIGNAL wired |

---

## 5. Network Configuration

### 5.1 Design Principle — Offline-First

All AUTARCH nodes operate fully offline. There are **no external network dependencies** at runtime.
The only permitted network traffic is within the isolated pilot LAN segment.

```
┌─────────────────────────────────────────────────────────────────┐
│  Eau Claire Pilot LAN (192.168.88.0/24 — isolated)             │
│                                                                 │
│  [SAM-DAVEY-01..05]  [BOLTON-01..03]                           │
│         │                    │                                  │
│         └────────────────────┘                                  │
│                    │                                            │
│            [AUTARCH-INFER-01]   ← Inference server             │
│            [AUTARCH-MIRROR]     ← Git + package mirror          │
│                    │                                            │
│              [Firewall]  ← All internet egress BLOCKED          │
└─────────────────────────────────────────────────────────────────┘
```

### 5.2 SDBP Blind Auction — Local IPC

The Sovereign Data Brokerage Protocol (SDBP) uses **local IPC only** — named pipes on Windows,
Unix domain sockets on Linux. No TCP/IP is involved in auction mechanics.

```powershell
# Windows — SDBP daemon on named pipe
cargo run --bin sdbp -- daemon --ipc-path \\.\pipe\autarch-sdbp

# Verify SDBP daemon is listening
[System.IO.File]::Exists('\\.\pipe\autarch-sdbp')   # Should be True
```

```bash
# Linux — SDBP daemon on Unix socket
mkdir -p /run/autarch
cargo run --bin sdbp -- daemon --ipc-path /run/autarch/sdbp.sock

# Verify
ls -la /run/autarch/sdbp.sock
```

**SDBP Auction Data Categories** (enforce via `DataCategory` enum in `sdbp/src/types.rs`):

| Category | Sam Davey K–5 | Bolton Refuge House | Notes |
|:---|:---:|:---:|:---|
| `Educational` | ✅ | ✅ | Always permitted |
| `Creative` | ✅ | ✅ | Always permitted |
| `WorkforceReentry` | ❌ | ✅ | Bolton only |
| `LegalAid` | ❌ | ✅ | Bolton only |
| `AdultContent` | ❌ | ❌ | Globally prohibited |
| `Financial` | ❌ | ✅ (restricted) | SDBP token audited |

### 5.3 Venice AI Bridge — DIEM Gateway

Venice AI inference routes through the **DIEM (Distributed Inference Engine Mesh) gateway**,
which runs on the local inference server. The Venice API key is stored in the OS Secret Store —
never in `.env` or any file on disk.

```powershell
# Configure Venice bridge to point at local DIEM gateway
# (Set ACCORDION_BE_URL to the local inference server address)
[System.Environment]::SetEnvironmentVariable(
    "ACCORDION_BE_URL",
    "http://192.168.88.250:8080",
    "Machine"
)

# Venice API key — stored in Windows Credential Manager
# (Populated by scripts\rotate-keys.sh during initial setup)
# At runtime, krypt-db reads this via the `keyring` crate (Article V.1)
cmdkey /generic:autarch-os /user:VENICE_API_KEY /pass:<SEALED_KEY>

# Verify Venice bridge connectivity (local only)
cargo run --bin ramgenie -- ping-venice
# Expected: Venice bridge OK — model: qwen-2.5-coder-32b (local DIEM)
```

### 5.4 Firewall Rules

#### Windows Firewall (PowerShell — run as Administrator)

```powershell
# Block ALL outbound internet traffic — only allow LAN segment
New-NetFirewallRule -DisplayName "AUTARCH Block Internet Egress" `
    -Direction Outbound `
    -Action Block `
    -RemoteAddress Internet `
    -Profile Any

# Allow SDBP named pipe (IPC — no network rule needed; local only)

# Allow internal LAN communication (192.168.88.0/24)
New-NetFirewallRule -DisplayName "AUTARCH LAN Allow" `
    -Direction Outbound `
    -Action Allow `
    -RemoteAddress "192.168.88.0/24" `
    -Profile Any

# Allow Accordion-BE local API (port 3000 — localhost only)
New-NetFirewallRule -DisplayName "AUTARCH Accordion-BE Local" `
    -Direction Inbound `
    -Action Allow `
    -LocalPort 3000 `
    -Protocol TCP `
    -RemoteAddress "127.0.0.1" `
    -Profile Any

# Verify rules
Get-NetFirewallRule -DisplayName "AUTARCH*" | Select-Object DisplayName, Action, Direction, Enabled
```

#### Linux (ufw)

```bash
# Default deny all
sudo ufw default deny incoming
sudo ufw default deny outgoing

# Allow LAN segment
sudo ufw allow out to 192.168.88.0/24
sudo ufw allow in from 192.168.88.0/24

# Allow localhost for Accordion-BE
sudo ufw allow out to 127.0.0.1 port 3000 proto tcp
sudo ufw allow in from 127.0.0.1 to any port 3000

# Allow SDBP Unix socket (no ufw rule needed — filesystem permissions only)
sudo chmod 660 /run/autarch/sdbp.sock
sudo chown autarch:autarch /run/autarch/sdbp.sock

sudo ufw enable
sudo ufw status verbose
```

---

## 6. Krypt.DB Initialization

### 6.1 Architecture Overview

Krypt.DB is AUTARCH's encrypted storage layer. All data is encrypted at rest with **AES-256-GCM**.
The master key is derived from the vault password using **Argon2id**. Sessions are RAM-only —
`ZeroTraceSession::wipe()` is called on every process exit, leaving no decrypted data on disk.

There is **no SQL**, **no WAL**, and **no journal files**. Storage uses a **Sled ring** (embedded
B-tree) wrapped in the AES-256-GCM cipher layer.

### 6.2 Vault Password Management

**Critical:** The vault master password is site-specific and must be:
- Generated with `scripts/rotate-keys.sh --generate-new`
- Stored in a **physical sealed envelope** at the site (not digitally)
- Stored in the **OS Secret Store** (Windows Credential Manager / Linux secret-tool)
- Never written to any file, `.env`, or log

```powershell
# Windows — store vault password in Credential Manager
$VaultPassword = Read-Host "Enter vault master password" -AsSecureString
$BSTR = [System.Runtime.InteropServices.Marshal]::SecureStringToBSTR($VaultPassword)
$PlainPassword = [System.Runtime.InteropServices.Marshal]::PtrToStringAuto($BSTR)
cmdkey /generic:autarch-os /user:KRYPT_DB_VAULT_PASSWORD /pass:$PlainPassword
[System.Runtime.InteropServices.Marshal]::ZeroFreeBSTR($BSTR)
$PlainPassword = $null

# Verify it was stored (should not display the password)
cmdkey /list:autarch-os
```

```bash
# Linux — store vault password in Secret Service
secret-tool store --label="AUTARCH Krypt.DB Vault Password" service autarch-os username KRYPT_DB_VAULT_PASSWORD
# Prompts for password — type it and press Enter

# Verify
secret-tool lookup service autarch-os username KRYPT_DB_VAULT_PASSWORD | wc -c
# Should output a non-zero character count (the password length)
```

### 6.3 Database Initialization

```powershell
# Initialize the Krypt.DB vault (first-time setup only)
# The binary reads the vault password from the OS Secret Store via the `keyring` crate

$env:KRYPT_DB_PATH = "C:\autarch-data\krypt.db"   # Windows
# Linux: export KRYPT_DB_PATH=/opt/autarch-data/krypt.db

# Create data directory with restricted permissions
New-Item -ItemType Directory -Path "C:\autarch-data" -Force
icacls "C:\autarch-data" /inheritance:r /grant:r "SYSTEM:(OI)(CI)F" "$env:USERNAME:(OI)(CI)F"

cargo run --bin krypt-db -- init --path $env:KRYPT_DB_PATH
# Prompts: "Enter vault master password:" — retrieve from sealed envelope
# Output: "Krypt.DB initialized. Seal: <fingerprint>"
```

### 6.4 Tree Creation

Krypt.DB organizes data into named trees (analogous to namespaces). Create the standard trees
for each deployment:

```powershell
# Create standard trees for production deployment
$KryptCmd = "cargo run --bin krypt-db --"

# Tasks tree — BSM-C pipeline task queue
& $KryptCmd.Split() tree create tasks --path $env:KRYPT_DB_PATH

# Ledger tree — SDBP token ledger and audit trail
& $KryptCmd.Split() tree create ledger --path $env:KRYPT_DB_PATH

# Keys tree — sovereign identity key material (ML-DSA-65 + Ed25519)
& $KryptCmd.Split() tree create keys --path $env:KRYPT_DB_PATH

# Sessions tree — Zero-Trace session state (RAM-backed; persisted as encrypted blobs)
& $KryptCmd.Split() tree create sessions --path $env:KRYPT_DB_PATH

# Verify all trees
& $KryptCmd.Split() tree list --path $env:KRYPT_DB_PATH
# Expected: tasks, ledger, keys, sessions
```

### 6.5 Sovereign Identity Initialization

Each node generates a unique `SovereignIdentity` (ML-DSA-65 + Ed25519 dual-sign keypair) on
first boot. Keys are stored in the `keys` tree encrypted by the vault master key.

```powershell
# Generate node sovereign identity
cargo run --bin krypt-db -- identity init --node-id SAM-DAVEY-01 --path $env:KRYPT_DB_PATH
# Output: "SovereignIdentity created. ML-DSA-65 public key: <hex>"

# Export public key for enrollment with the site Merkle log
cargo run --bin krypt-db -- identity export-public --path $env:KRYPT_DB_PATH
# Output: public key hex — record in site inventory document
```

### 6.6 Panic-Wire (Dual-Trigger Scuttle Protocol)

Krypt.DB includes a dual-trigger panic-wire that wipes all vault data if tamper conditions are
detected. Configure the security file before going live:

```powershell
# Initialize security file (enables panic-wire monitoring)
cargo run --bin krypt-db -- security init --path $env:KRYPT_DB_PATH

# Verify safety status
cargo run --bin krypt-db -- security check --path $env:KRYPT_DB_PATH
# Expected: SafetyStatus::Safe
```

> **Warning:** `trigger_wipe()` is irreversible. The vault cannot be recovered without the master
> password AND the original key material. Ensure physical backup of sealed envelopes exists.

---

## 7. Nine Gates Pre-flight Checklist

Run `cargo run --bin crucible -- validate .` to execute all gates automatically.
The table below describes each gate and its manual verification command.

| Gate | Name | Constitutional Basis | Pass Condition |
|:---:|:---|:---|:---|
| 1 | Type Safety | Article IV.1 | All types resolve; no `unwrap()` on `None` paths |
| 2 | Security Scan | Article III + V | No hardcoded secrets, no forbidden patterns |
| 3 | Dependency Integrity | Article III.1 | `cargo deny check` exits 0; no advisories |
| 4 | Compliance Check | Article I–IX | Constitution Articles enforced in all crates |
| 5 | Performance Bounds | Article IV.1 | ADHDAI intent < 340 ms; Krypt.DB ops < 10 ms |
| 6 | Memory Safety | Article VIII | No `unsafe` blocks outside designated crates |
| 7 | API Contract | Article IV.2 | All Accordion-BE endpoints match `.autarch.yaml` |
| 8 | Schema Conformance | Article IV.3 | Entity schemas match migrations and types |
| 9 | Philosophy (Zero-Trace) | Article II | No `localStorage`, `indexedDB`, telemetry |

### 7.1 Automated Gate Run

```powershell
# Run all nine gates — fail-fast on first Critical/High violation
cargo run --bin crucible -- validate . --fail-on critical,high

# Run a specific gate only (e.g., Gate 9 — Philosophy/Zero-Trace)
cargo run --bin crucible -- gate 9 .

# Output validation report as JSON (for CI artifact upload)
cargo run --bin crucible -- validate . --format json > crucible-report.json
```

### 7.2 Manual Gate Verification Commands

```powershell
# Gate 1 — Type Safety: build with all warnings as errors
cargo build --all 2>&1 | Select-String "error"
# Expected: no output

# Gate 2 — Security Scan: no hardcoded secrets
$patterns = @("AKIA", "sk-", "ghp_", "xoxb-", "VENICE_API_KEY\s*=\s*['\"]")
Get-ChildItem -Recurse -Include "*.rs","*.toml","*.yaml" | `
    Select-String -Pattern ($patterns -join "|") | `
    Where-Object { $_.Path -notmatch "\.env\.example" }
# Expected: no output

# Gate 3 — Dependency Integrity
cargo deny check
# Expected: exit code 0

# Gate 6 — Memory Safety: audit unsafe usage
grep -rn "unsafe" --include="*.rs" . | grep -v "// SAFETY:"
# Expected: only designated crates (krypt-db encryption internals)

# Gate 9 — Philosophy/Zero-Trace
$forbidden = @("localStorage","sessionStorage","indexedDB","sendBeacon","document\.cookie",
               "firebase","google-analytics","mixpanel","segment","amplitude",
               "sentry\.io","hotjar","fullstory","logrocket","fingerprint")
Get-ChildItem -Recurse -Include "*.ts","*.tsx","*.js" | `
    Select-String -Pattern ($forbidden -join "|")
# Expected: no output
```

### 7.3 Pre-flight Sign-off

Before going live, record the gate results in the site deployment log:

```
Site: SAM-DAVEY-01
Date: YYYY-MM-DD
Operator: <name>
Genesis Seal: DE8593075E09B7B42B096E513BD27E5CB95798F3FF500F9EF2B97B40EC611BBC
Gate 1 (Type Safety):           PASS
Gate 2 (Security Scan):         PASS
Gate 3 (Dependency Integrity):  PASS
Gate 4 (Compliance Check):      PASS
Gate 5 (Performance Bounds):    PASS
Gate 6 (Memory Safety):         PASS
Gate 7 (API Contract):          PASS
Gate 8 (Schema Conformance):    PASS
Gate 9 (Philosophy/Zero-Trace): PASS
Signature: <ML-DSA-65 signature of this log entry>
```

---

## 8. Rollback Procedure

### 8.1 When to Roll Back

Roll back immediately if any of the following are observed after deployment:

- A Nine Gates gate fails post-deployment (Gate 2, 6, or 9 especially)
- `crucible validate` reports any `Severity::Critical` or `Severity::High` violation
- The Genesis Seal does not match for the deployed build
- Krypt.DB reports `SafetyStatus::Compromised` or `is_panic_active()` returns true
- SDBP daemon fails to start or IPC socket is inaccessible

### 8.2 Standard Rollback (scripts/rollback.sh)

```bash
# Dry-run first — see what would happen
bash scripts/rollback.sh --to v4.0.0 --dry-run

# Execute rollback to a specific signed tag
bash scripts/rollback.sh --to v4.0.0

# The script performs:
# 1. Verifies the target tag exists and checks ML-DSA-65 + Ed25519 genesis signature
# 2. Checks that the working directory is clean
# 3. git checkout <tag>
# 4. cargo build --all --release (rebuilds from verified tag)
```

```powershell
# PowerShell equivalent (Windows — if bash is not available)
git stash                           # Stash any uncommitted changes
git tag --list "v*" | Sort-Object   # List available rollback targets

# Verify target tag integrity before checkout
git tag -v v4.0.0                   # Verify ML-DSA signature on tag

# Checkout and rebuild
git checkout v4.0.0
cargo build --all --release

# Verify Genesis Seal of the rolled-back build
cargo run --bin genesis -- verify docs/test-run-v1.4.log
```

### 8.3 Emergency Rollback (Krypt.DB Wipe)

If the node is compromised and the vault must be wiped before rollback:

```powershell
# IRREVERSIBLE — only execute on explicit authorization from site lead
cargo run --bin krypt-db -- security wipe --path $env:KRYPT_DB_PATH --confirm WIPE-CONFIRMED

# After wipe: re-initialize vault from scratch (Section 6.3)
# Retrieve master password from physical sealed envelope
cargo run --bin krypt-db -- init --path $env:KRYPT_DB_PATH
```

### 8.4 Key Rotation After Rollback

After any rollback triggered by a security event, rotate all secrets:

```bash
# Rotate all OS keyring secrets (interactive — prompts for each)
bash scripts/rotate-keys.sh --generate-new

# Revoke the old Ed25519/ML-DSA-65 signing key if compromised
bash scripts/rotate-keys.sh --revoke-old --key-id <KEY_ID>

# Re-sign CONSTITUTION.md with the new key
# (rotate-keys.sh does this automatically when --generate-new is used)

# Document the rotation in GOVERNANCE.md and genesis-log.json
bash scripts/update-merkle.sh --artifact=CONSTITUTION.md --version="$(date +%Y.%m.%d)-keyrota"
```

### 8.5 Rollback Verification

After rollback completes, re-run the full pre-flight checklist:

```powershell
# Verify Genesis Seal of rolled-back build
cargo run --bin genesis -- verify docs/test-run-v1.4.log

# Re-run Nine Gates
cargo run --bin crucible -- validate .

# Verify Krypt.DB integrity
cargo run --bin krypt-db -- security check --path $env:KRYPT_DB_PATH

# Restart SDBP daemon
cargo run --bin sdbp -- daemon --ipc-path \\.\pipe\autarch-sdbp
```

---

## 9. Eau Claire Pilot Configuration

### 9.1 Site Overview

| Site | Code Prefix | Node Count | Population | Primary Use |
|:---|:---|:---:|:---|:---|
| Sam Davey Elementary | `SAM-DAVEY-` | 5 | K–5 students (ages 5–11) | Educational AI coding |
| Bolton Refuge House | `BOLTON-` | 3 | Adults in workforce reentry | Coding + job skills |

### 9.2 BSM-C Pipeline Resource Limits

Resource limits are enforced at the `highway` routing layer. Configure in `.autarch.yaml` per
deployment profile:

```yaml
# Sam Davey Elementary profile (K-5)
highway:
  profile: k5-education
  limits:
    max_concurrent_sessions: 30       # 5 nodes × 6 sessions each
    intent_timeout_ms: 500            # Generous for young learners
    bsm_c_compile_timeout_ms: 10000   # 10 s max per L0→L4 pipeline run
    max_output_tokens: 256            # Keep responses short for K-5
    max_context_window_tokens: 2048   # Reduce to limit RAM usage

# Bolton Refuge House profile (workforce reentry)
highway:
  profile: workforce-reentry
  limits:
    max_concurrent_sessions: 15       # 3 nodes × 5 sessions each
    intent_timeout_ms: 1000
    bsm_c_compile_timeout_ms: 30000   # 30 s — allow longer for complex tasks
    max_output_tokens: 1024
    max_context_window_tokens: 8192
```

### 9.3 Content Filtering via SDBP Categories

Content filtering is enforced at the **SDBP bid phase** using `DataCategory` allowlists.
Bids for disallowed categories are rejected before the commitment phase.

```rust
// Allowlist configuration per site — set in sdbp daemon startup args
// Sam Davey Elementary
const SAM_DAVEY_ALLOWED_CATEGORIES: &[DataCategory] = &[
    DataCategory::Educational,
    DataCategory::Creative,
];

// Bolton Refuge House
const BOLTON_ALLOWED_CATEGORIES: &[DataCategory] = &[
    DataCategory::Educational,
    DataCategory::Creative,
    DataCategory::WorkforceReentry,
    DataCategory::LegalAid,
];
```

```powershell
# Start SDBP daemon with Sam Davey content profile
cargo run --bin sdbp -- daemon `
    --ipc-path \\.\pipe\autarch-sdbp `
    --allowed-categories educational,creative `
    --site-id SAM-DAVEY-01

# Start SDBP daemon with Bolton content profile
cargo run --bin sdbp -- daemon `
    --ipc-path \\.\pipe\autarch-sdbp `
    --allowed-categories educational,creative,workforce-reentry,legal-aid `
    --site-id BOLTON-01
```

### 9.4 K–5 Specific Settings

```yaml
# .autarch.yaml additions for Sam Davey deployment
bsm_c:
  response_style: simplified          # BSM-C L1 crystallizer → simplified English output
  max_code_complexity: low            # Reject BSM-C specs that generate complex code
  require_comments: true              # Every generated function must include a docstring

adhdai:
  burst_mode: guided                  # Guided burst — smaller intent chunks for K-5
  vocabulary_level: elementary        # llama-3.3-70b system prompt: elementary vocabulary

soul_garden:
  lifecycle:
    germination_timeout_ms: 60000     # 1 minute max for K-5 task germination
    compost_on_idle_ms: 300000        # Compost idle entities after 5 minutes

zero_trace:
  session_max_duration_ms: 3600000   # Force session wipe after 60 minutes (school period)
```

### 9.5 Workforce Reentry (Bolton) Specific Settings

```yaml
# .autarch.yaml additions for Bolton Refuge House deployment
bsm_c:
  response_style: professional        # Professional output for résumé/job application tasks
  max_code_complexity: medium
  require_comments: true

adhdai:
  burst_mode: full                    # Full burst scheduling for adult learners
  vocabulary_level: standard

sovereign_escrow:
  split_model: "97/3"                 # Post-payoff perpetual split (Article IX — Economic Constitution)
  token_type: SkillToken              # Workforce reentry skill tokens

zero_trace:
  session_max_duration_ms: 7200000   # 2-hour sessions for Bolton (longer workshops)
```

### 9.6 Node Naming Convention and Inventory

```
Sam Davey Elementary:
  SAM-DAVEY-01  (Classroom A — Teacher station)
  SAM-DAVEY-02  (Classroom A — Student station 1)
  SAM-DAVEY-03  (Classroom A — Student station 2)
  SAM-DAVEY-04  (Classroom B — Student station 1)
  SAM-DAVEY-05  (Classroom B — Student station 2)

Bolton Refuge House:
  BOLTON-01     (Main lab — Facilitator station)
  BOLTON-02     (Main lab — Participant station 1)
  BOLTON-03     (Main lab — Participant station 2)

Inference server:
  AUTARCH-INFER-01  (192.168.88.250 — qwen-2.5-coder-32b + llama-3.3-70b)

Git/package mirror:
  AUTARCH-MIRROR    (192.168.88.251 — offline git mirror + cargo registry)
```

### 9.7 Site-Specific Environment Variables

```powershell
# Set on each node — use node-specific values
[System.Environment]::SetEnvironmentVariable("AUTARCH_NODE_ID",    "SAM-DAVEY-01",          "Machine")
[System.Environment]::SetEnvironmentVariable("AUTARCH_SITE_CODE",  "SAM-DAVEY",             "Machine")
[System.Environment]::SetEnvironmentVariable("AUTARCH_SITE_PROFILE","k5-education",          "Machine")
[System.Environment]::SetEnvironmentVariable("ACCORDION_BE_URL",   "http://192.168.88.250:8080", "Machine")
[System.Environment]::SetEnvironmentVariable("ZERO_TRACE_MODE",    "true",                  "Machine")
[System.Environment]::SetEnvironmentVariable("AUTARCH_BUILD_TARGET","local",                 "Machine")
```

---

## 10. CI/CD Pipeline

### 10.1 Pipeline Architecture

The CI/CD system runs on GitHub Actions and is defined in `.github/workflows/`. All jobs run on
GitHub-hosted runners — the pipeline validates and signs artifacts, but **never deploys directly
to pilot nodes** (airgap prevents it). Artifacts are transferred to nodes via offline media.

```
Push to main/develop/feature/**
        │
        ▼
┌──────────────────┐    ┌──────────────────┐    ┌──────────────────┐
│   validate.yml   │    │   build.yml      │    │ security-audit   │
│                  │    │                  │    │                  │
│ • Format check   │    │ • ubuntu-latest  │    │ • cargo-audit    │
│ • Clippy         │    │ • windows-latest │    │ • Secret scan    │
│ • Tests          │    │ • macos-latest   │    │ • Zero-Trace scan│
│ • cargo deny     │    └──────────────────┘    └──────────────────┘
│ • Nine Gates     │
│ • Gate 9 audit   │
│ • Monitor check  │
└────────┬─────────┘
         │ (main branch only)
         ▼
┌──────────────────┐    ┌──────────────────┐
│   sbom job       │    │   sign job       │
│                  │    │                  │
│ • cargo-cyclonedx│───▶│ • cargo build    │
│ • Upload SBOM    │    │ • cosign signing │
└──────────────────┘    │ • Merkle update  │
                        │ • Upload artifacts│
                        └──────────────────┘
```

### 10.2 Validation Pipeline (`.github/workflows/validate.yml`)

This is the primary gate. Every push and PR runs this workflow. It must pass before merging.

Key steps and their constitutional basis:

| Step | Command | Article |
|:---|:---|:---|
| Format check | `cargo fmt --all -- --check` | IV.3 |
| Build | `cargo build --all` | IV.1 |
| Clippy | `cargo clippy --all-targets -- -D warnings` | IV.2 |
| Tests | `cargo test --all` | IV.1 |
| Dependency audit | `cargo deny check` | III.1 |
| Nine Gates | `cargo run --bin crucible -- validate ./` | IV.1 |
| Zero-Trace gate | `cargo run --bin crucible -- gate 9 ./` | II |
| Monitor check | `cargo run --bin monitor -- check` | II |

### 10.3 Build Matrix (`.github/workflows/build.yml`)

Cross-platform build verification runs on every push to `main`:

```yaml
strategy:
  matrix:
    os: [ubuntu-latest, windows-latest, macos-latest]
```

### 10.4 Manual Release Gate (`.github/workflows/manual.yml`)

Production releases require **explicit human authorization** via `workflow_dispatch`. This
satisfies the separation-of-duties requirement (SOX Section 404 / GOVERNANCE.md).

```bash
# Trigger a production release (from a signed tag)
# 1. Create and sign the tag locally
git tag -s v4.0.1 -m "AUTARCH BSM-C v7.0.0 — Nine Gates validated, Zero-Trace compliant"

# 2. Push the tag (triggers the manual release gate)
git push origin v4.0.1

# 3. Authorize the release in GitHub Actions UI (manual approval required)
# 4. CI runs: validate → sbom → sign → upload artifacts

# OR: use the release script for local validation before tagging
bash scripts/release.sh --version=4.0.1 --dry-run   # Dry run first
bash scripts/release.sh --version=4.0.1             # Actual release
```

### 10.5 Artifact Transfer to Airgapped Nodes

Since pilot nodes have no internet access, signed artifacts are transferred via offline media:

```powershell
# On build host: download artifacts from GitHub Actions to transfer media
# (artifacts are uploaded by the sign job as a zip)

# Verify cosign signatures on downloaded artifacts
cosign verify-blob `
    --signature target/release/autarch-ide.exe.cosign.sig `
    --certificate-identity "https://github.com/hammurabi-coding-company/autarch-sovereign/.github/workflows/validate.yml@refs/heads/main" `
    --certificate-oidc-issuer "https://token.actions.githubusercontent.com" `
    target/release/autarch-ide.exe

# Transfer to USB drive (encrypted with VeraCrypt)
# Copy artifacts + genesis-log.json + sbom.json to USB
# Transport USB to site — verify checksums on arrival

# On pilot node: install from USB
Copy-Item E:\autarch-release\* "C:\autarch-target\release\" -Recurse

# Verify Genesis Seal after transfer
cargo run --bin genesis -- verify docs/test-run-v1.4.log
```

### 10.6 Offline Package Mirror Setup

To support `cargo build` on airgapped nodes, configure the Cargo registry mirror:

```toml
# Add to .cargo/config.toml on each pilot node
[source.crates-io]
replace-with = "autarch-mirror"

[source.autarch-mirror]
registry = "sparse+http://192.168.88.251/cargo/"
```

```bash
# On AUTARCH-MIRROR server: set up cargo registry mirror
# Using cargo-local-registry or panamax
cargo install panamax
panamax mirror /opt/cargo-mirror --init
panamax mirror /opt/cargo-mirror sync
# Serve via nginx or caddy on port 80
```

---

## Appendix A — Quick Reference Card

```
BUILD:      cargo build --all --release
TEST:       cargo test --all               (target: 534 passed, 0 failed)
VALIDATE:   cargo run --bin crucible -- validate .
GENESIS:    cargo run --bin genesis -- verify docs/test-run-v1.4.log
SDBP:       cargo run --bin sdbp -- daemon --ipc-path \\.\pipe\autarch-sdbp
ROLLBACK:   bash scripts/rollback.sh --to v<TAG>
KEY ROTATE: bash scripts/rotate-keys.sh --generate-new
RELEASE:    bash scripts/release.sh --version=<VERSION>

SEAL v1.4:  DE8593075E09B7B42B096E513BD27E5CB95798F3FF500F9EF2B97B40EC611BBC
TESTS:      534 passed / 0 failed
ALGORITHM:  SHA3-256 (NIST FIPS 202)
SIGNING:    ML-DSA-65 (NIST FIPS 204) + Ed25519 (dual-sign)
ENCRYPTION: AES-256-GCM (Krypt.DB) / ML-KEM-768 (key encapsulation)
```

## Appendix B — Stub Mode Limitations

The following features require production hardware not present on T440s units.
They operate in **stub mode** and log a warning — they do not block deployment:

| Feature | Crate | Stub Behavior | Required Hardware |
|:---|:---|:---|:---|
| TPM 2.0 seal/unseal | `krypt-db/keys/tpm.rs` | Returns `TpmError::StubMode` | TPM 2.0 chip |
| YubiKey PIV | `krypt-db/keys/yubikey.rs` | Returns stub error | YubiKey 5 |
| eBPF BPF monitor | `monitor/src/ebpf/` | Userspace fallback active | Linux + `CAP_BPF` |
| TEE attestation | `scripts/tee-attest.sh` | Stub script — no-op | Intel SGX or AMD SEV |
| CONSTITUTION.sig | Repo root | ✅ Ed25519 signed (2026-04-27) | `sovereign.ed25519.pub` committed; `genesis boot` Gate 9 PASS |

## Appendix C — Constitution Article Reference

| Article | Topic | Deployment Implication |
|:---|:---|:---|
| I | Identity Sovereignty | Server-side auth only; no client-side token storage |
| II | Zero-Trace | `ZERO_TRACE_MODE=true` always; session wipe on exit |
| III | Dependency Sovereignty | `cargo deny check` must pass; no unapproved licenses |
| IV | Build Sovereignty | All 9 gates must pass; `clippy -D warnings` |
| V | Hardware Key Sovereignty | Secrets in OS Secret Store; rotate every 12 months |
| VI | Sovereign Data Rights | SDBP categories enforced; no external data brokers |
| VII | Economic Sovereignty | 97/3 post-payoff split enforced by `sovereign-escrow` |
| VIII | Error Sovereignty | No `panic!` in lib code; `Result<SovereignError>` only |
| IX | Release Sovereignty | Signed tags; Merkle log updated; SBOM generated |
