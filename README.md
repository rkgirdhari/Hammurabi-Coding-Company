# AUTARCH Sovereign

AUTARCH Sovereign is a sovereign-first Rust workspace centered on a primary CLI IDE (`autarch-ide`), a native/WASM GUI (`origami-fe`), a Nine Gates validator (`crucible`), and artifact sealing via `genesis`.

## Phase 1 validation snapshot

- **Primary artifact under review:** `autarch-ide`
- **Workspace version:** `7.0.0`
- **Language/runtime:** Rust stable workspace
- **Current frontend:** pure Rust `egui`/`eframe`
- **Legacy path note:** the GUI crate still lives at `origami-fe\src-tauri`, but Tauri has been purged; the path name is retained to avoid broad churn during the migration

## Primary entrypoints

| Surface | Binary / crate | Purpose |
| --- | --- | --- |
| CLI IDE | `autarch-ide` | L0→L4 pipeline orchestration, recall, and pipeline inspection |
| GUI shell | `autarch-ide-gui` in `origami-fe\src-tauri` | Native/WASM `egui` frontend for the same sovereign pipeline |
| Validator | `crucible` | Nine Gates validation and targeted gate runs |
| Artifact sealing | `genesis` | Merkle log, signature, and artifact verification |
| Backend | `accordion-be` | Axum service layer for sovereign backend flows |

## Phase 1 install and build

### Prerequisites

- Rust stable `>= 1.75`
- Cargo
- Git

### Build the primary CLI

```powershell
cargo build -p autarch-ide
```

### Build the Phase 1 release artifact

```powershell
cargo build --release -p autarch-ide
```

Local release artifact paths:

- **Windows:** `target\release\autarch-ide.exe`
- **Linux/macOS:** `target/release/autarch-ide`

### Show CLI help

```powershell
cargo run -p autarch-ide -- --help
```

## One working example

Print the pipeline map in development mode:

```powershell
cargo run -p autarch-ide -- --passphrase "phase1-demo" --dev pipeline
```

That command exercises the sovereignty boot path and then prints the active L0→L4 pipeline stages.

## Release validation

Verify a locally built artifact with `genesis`:

```powershell
cargo run --bin genesis -- verify target\release\autarch-ide.exe
```

If you are validating on a non-Windows host, replace the path with `target/release/autarch-ide`.

## What is implemented now

- Real multi-crate Rust workspace with CLI, GUI, validator, signing, backend, and protocol crates
- `autarch-ide` commands for `build`, `recall`, and `pipeline`
- `crucible` validation workflow and GitHub Actions validation pipeline
- `genesis` artifact verification path
- Native GUI crate already positioned on `egui`/`eframe`

## Current limitations

- The GUI crate path still uses the legacy `src-tauri` directory name even though the runtime is now `egui`/`eframe`
- Some product surfaces remain mid-migration from older Tauri/React-era documentation
- Hardware-backed TPM/YubiKey/TEE flows still require physical-device completion paths
- External AI-backed flows depend on optional Venice configuration and are not required for the offline CLI path

## Documentation map

| File | Purpose |
| --- | --- |
| `docs\ROADMAP.md` | Current state, phases, and carry-forward debt |
| `docs\deployment_config.md` | Build, deployment, and artifact verification instructions |
| `docs\ARCHITECTURE.md` | System architecture overview |
| `docs\KB\faq.md` | Operator FAQ |
| `docs\KB\troubleshooting.md` | Common failure modes and remedies |

## Phase 1 review guidance

If you are performing a private validation pass, the highest-value checks are:

1. `autarch-ide` CLI flow and operator ergonomics
2. clarity of first-run prerequisites and error messages
3. release artifact verification path with `genesis`
4. consistency between CLI, GUI, and documentation surfaces

## License

See `LICENSE`.
