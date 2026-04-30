# Contributing to AUTARCH OS

**Maintained by:** R.K. Girdhari, Hammurabi Coding Company

## Sovereign Guidelines

All contributions must uphold the AUTARCH Sovereignty Constitution (`CONSTITUTION.md`).
PRs that violate Articles I-IX will be rejected by the Nine Gates CI pipeline.

## Before You Contribute

1. Read `CONSTITUTION.md` — Articles I-IX are non-negotiable
2. Run `bash validate.sh` — all 9 Gates must pass locally
3. Read `docs/ARCHITECTURE.md` — understand the system before changing it

## Development Workflow

```bash
# 1. Fork and clone
git clone https://github.com/hammurabi-coding-company/autarch-os
cd autarch-os

# 2. Set up environment (dev mode allowed)
export AUTARCH_BUILD_TARGET=dev
cp .env.example .env  # Fill in dev keys

# 3. Install Rust toolchain
rustup update stable
rustup component add clippy rustfmt miri

# 4. Build
cargo build --all

# 5. Validate before committing
bash validate.sh
```

## Commit Standards

- Commits must be descriptive and reference BSM-C markers where applicable (PGP/GPG permanently prohibited — Article IX.3)
- Format: `type(scope): description` — e.g., `fix(krypt-db): correct AES nonce reuse`
- Types: `feat`, `fix`, `refactor`, `test`, `docs`, `deps`, `security`

## Nine Gates Requirements for PRs

| Gate | Requirement |
| --- | --- |
| 1 Type Safety | No `.unwrap()` in new code without justification |
| 2 Security Scan | No hardcoded secrets, no `unimplemented!()` in public paths |
| 3 Dependency Integrity | New deps must pass `cargo deny check` |
| 4 Compliance | License field in new `Cargo.toml` files |
| 5 Performance | No blocking calls in async context |
| 6 Memory Safety | `unsafe` blocks require `// SAFETY:` comment |
| 7 API Contract | Public functions require doc comments |
| 8 Schema Conformance | API structs require `#[derive(Serialize, Deserialize)]` |
| 9 Philosophy | **Zero absolute prohibition:** `localStorage`, Firebase, analytics |

## What We Will NOT Accept

- Any code that uses `localStorage`, `sessionStorage`, or `IndexedDB`
- Any telemetry, analytics, or error-reporting SDK integration
- Any third-party CDN dependency in the frontend
- `panic!` for Constitution violations (must use `Result<SovereignError>`)
- Hardcoded secrets of any kind
- GPL-licensed dependencies

## Review Process

1. CI must be green (all jobs in `validate.yml`)
2. At least one core team member review
3. Sovereign Architect sign-off for changes to `constitution/`, `krypt-db/`, `genesis/`
4. Manual gate required for production releases (see `.github/workflows/manual.yml`)
