# AUTARCH OS — Governance

**Version:** 4.0.0
**Owner:** Hammurabi Coding Company

## Roles

### Sovereign Architect

**Current:** R.K. Girdhari — <hcc@hammurabicodingcompany.com>

Responsibilities:

- Final authority on `CONSTITUTION.md` changes
- Signs all production releases (ML-DSA-65 + Ed25519 via `genesis sign`)
- Approves changes to `constitution/`, `krypt-db/`, `genesis/`
- Controls Ed25519/ML-DSA-65 key rotation schedule

### Core Maintainers

- Review and merge PRs to `main`
- Run Nine Gates locally before approving
- Must pass Nine Gates (`crucible validate ./`) locally before merging

### Contributors

- Open PRs per `CONTRIBUTING.md`
- Must pass CI before review

---

## Release Process

| Step | Owner | Tool |
| --- | --- | --- |
| Validate | CI | `validate.yml` |
| Nine Gates | CI + Human | `crucible` |
| Build release | CI | `cargo build --release` |
| Sign artifacts | Sovereign Architect | `genesis sign` |
| SBOM | CI | `cargo cyclonedx` |
| Manual gate | Sovereign Architect | `manual.yml` |
| Tag + publish | CI | `scripts/release.sh` |
| Merkle log | CI | `genesis log` |

### Hotfix Process

Critical security fixes bypass the normal release schedule:

1. Create `hotfix/CVE-XXXX` branch
2. Apply minimal fix
3. Run `bash validate.sh --fast`
4. Sovereign Architect emergency sign-off
5. Tag as `v4.0.x-hotfix.N`

---

## Key Rotation Policy

Ed25519 + ML-DSA-65 keys used for artifact signing must be rotated:

| Trigger | Action |
| --- | --- |
| Every 12 months | Scheduled rotation via `scripts/rotate-keys.sh` |
| Key compromise | Immediate rotation + all prior releases re-signed |
| Team member departure | Immediate rotation |

Rotation procedure:

```bash
bash scripts/rotate-keys.sh --generate-new --revoke-old
```

All rotations are recorded in `genesis-log.json` (Merkle audit trail).

---

## Voting on Constitution Changes

Changes to `CONSTITUTION.md` require:

1. RFC opened as GitHub Discussion (minimum 14-day comment period)
2. Explicit approval from Sovereign Architect
3. Review by at least 2 core maintainers
4. All active PRs must pass Nine Gates with new Constitution version
5. Re-signing of `CONSTITUTION.sig`

---

## Dispute Resolution

Disputes about sovereignty compliance are resolved by:

1. Automated: `crucible validate` (binding for Gate 1-8)
2. Gate 9 (Philosophy): Sovereign Architect has final vote
3. Legal: AUTARCH Sovereign License v1.0, Section 4

---

*Last updated: 2026-03-29*
*Signed: R.K. Girdhari, Sovereign Architect*
