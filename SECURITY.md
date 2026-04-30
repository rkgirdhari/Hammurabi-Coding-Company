# Security Policy — AUTARCH OS

**Maintained by:** Hammurabi Coding Company
**Contact:** <hcc@hammurabicodingcompany.com>

## Supported Versions

| Version | Supported |
| --- | --- |
| 4.0.x | ✓ Active |
| < 4.0 | ✗ End of Life |

## Reporting a Vulnerability

**DO NOT** open a public GitHub issue for security vulnerabilities.

### Process

1. **Email:** Send a report to <hcc@hammurabicodingcompany.com>
2. **Note:** PGP is permanently prohibited (Article IX.3). Plain email is acceptable; include only the information listed below. Do not attach executable files.
3. **Include:**
   - Description of the vulnerability
   - Steps to reproduce
   - Affected component (crate name)
   - Severity assessment (Critical/High/Medium/Low)
   - Optional: proposed fix

### Response Timeline

| Step | Target |
| --- | --- |
| Acknowledgment | 48 hours |
| Initial assessment | 5 business days |
| Fix or mitigation | 30 days (critical: 7 days) |
| Public disclosure | 90 days (coordinated) |

## Security Architecture

AUTARCH OS is built on the following security principles (see `CONSTITUTION.md`):

- **Article II** — Zero-Trace: no localStorage, no telemetry, no persistent session artifacts
- **Article III** — Dependency Sovereignty: `cargo deny` on every build, no unknown licenses
- **Article V** — Hardware Key Sovereignty: TPM 2.0 binding, OS Secret Store
- **Article VIII** — Error Sovereignty: no `panic!` in Constitution violations, `Result<SovereignError>`

## Dependency Vulnerabilities

Dependency vulnerabilities are handled automatically via:

- `cargo deny check` in CI (blocks builds with active advisories)
- `cargo audit` in weekly security job
- Dependabot for automated dependency updates (see `.github/dependabot.yml`)

## Known Limitations (Stub Mode)

The following require **production hardware** and are stubs in the current build:

- **TPM 2.0** — `krypt-db/src/keys/tpm.rs` returns `TpmError::StubMode` without hardware
- **eBPF monitor** — `monitor/` requires `CAP_BPF`; userspace fallback is active otherwise
- **TEE attestation** — `scripts/tee-attest.sh` is a stub (SGX/SEV requires hardware)
