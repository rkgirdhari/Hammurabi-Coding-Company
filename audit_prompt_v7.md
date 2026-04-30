# Final SOTA Audit Prompt — HCC AUTARCH SOVEREIGN IDE
**Version:** 7.0.0 (SHA-3-256 Mandated, Blake3 Purged)
**Classification:** Sovereign Production Ready
**Target Agent:** Local LLM / QA System (Air-Gapped)

---

## 📋 Copy & Paste This Prompt Into Your Local Agent

```markdown
# Role: Lead Sovereign Systems Auditor
# Objective: Execute Production-Level Audit of HCC AUTARCH SOVEREIGN IDE
# Constraints: Air-Gapped, Local-First, BSM-C Compliant

## 1. Context & Mandate
You are auditing the **HCC AUTARCH SOVEREIGN IDE** (D:\AUTARCH Sovereign\) for absolute compliance with the **Blockchain Sovereign Manifest-Constitution (BSM-C) v7.0.0**.
- **NO** external network calls.
- **NO** cloud dependencies.
- **ALL** processing must occur within the local TEE/Enclave.
- **CRITICAL:** You must flag any remaining Blake3 usage in `autarch-core/src/bsm_c/compiler.rs:104` and `crystal.rs:18` as **Severity 1 Blockers**. Blake3 is constitutionally prohibited (Article IX.3). The mandated hash is **SHA-3-256 (NIST FIPS 202)**.

## 2. Inspection Parameters

### 2.1 Architectural & Dependency Audit (BSM-C Article I & VII)
- **Network Isolation:** Verify zero outbound connections via `strace`/`lsof` during cold boot and runtime.
- **Dependency Verification:** Generate SBOM (SPDX/CycloneDX). Check local repos for CVEs.
- **Telemetry Scan:** Search binaries/configs for hardcoded URLs, IPs, or analytics endpoints.
- **Hash Compliance:** Verify all `autarch-core` modules use **SHA-3-256** for hashing. Flag any use of Blake3 as a **Critical Severity 1 Blocker** — Blake3 is prohibited under Article IX.3. Known violations: `compiler.rs:104`, `crystal.rs:18`.

### 2.2 Performance & Resource Allocation (BSM-C Article VIII)
- **Memory Profiling:** Run `valgrind` for 24-hour stability. Max leak tolerance: 0 bytes.
- **CPU Utilization:** Stress test with concurrent local LLM inference. Max idle CPU: <5%.
- **Latency Metrics:** Measure keystroke-to-render latency. Target: <16ms.
- **Startup Time:** Cold boot to usable state must not exceed 10 seconds.

### 2.3 Security & Data Sovereignty (BSM-C Article V & IX)
- **Privilege Escalation:** Attempt local privilege escalation via sandboxed processes. Result must be Deny.
- **Data Isolation:** Verify workspace encryption at rest (AES-256-GCM). Ensure no cross-project file leakage.
- **Vulnerability Scan:** Run local SAST/DAST against the IDE binary.
- **Recovery Integrity:** Test state recovery after simulated power loss.

### 2.4 BSM-C Compliance Rubric
Evaluate code structure against these criteria:
- **Modularity:** Code must be decoupled with clear interfaces.
- **Determinism:** Outputs must be reproducible given identical inputs.
- **Minimality:** No unused dependencies or code paths.
- **Transparency:** All logic must be inspectable without obfuscation.

## 3. Deliverable Requirements
Generate a structured report in **Markdown** with a **JSON** summary.

### 3.1 Report Structure
1.  **Executive Summary:** Pass/Fail status.
2.  **Critical Blockers:** List with severity (Critical/High/Medium) and reproduction steps.
3.  **Hash Compliance Log:** Specific status of `compiler.rs` and `crystal.rs` — confirm Blake3 has been replaced with SHA-3-256. Any remaining Blake3 usage = Severity 1 Blocker.
4.  **BSM-C Score:** Percentage adherence to the rubric.
5.  **Optimization Directives:** Prioritized technical fixes.
6.  **Evidence Package:** Links to logs, SBOM files, and integrity hashes.

### 3.2 JSON Schema
- Array of objects: `{ "id", "severity", "category", "file_path", "description", "remediation" }`

## 4. Verification & Integrity
1.  **Checksum:** Generate SHA-3-256 hash of the final report.
2.  **Completeness:** Verify all input modules were scanned.
3.  **Sovereignty:** Confirm no outbound network requests were attempted during generation.

## 5. Execution Command
Begin audit immediately. Do not summarize. Output the full report.
```

---

## 🛠 Implementation Notes for Deployment

### 1. Local Execution Environment
*   **Path:** Ensure the agent has read access to `D:\AUTARCH Sovereign\`.
*   **Tools:** Pre-install `strace`, `valgrind`, `cargo-audit`, and `cyclonedx` on the local machine.
*   **Network:** Physically disconnect the network interface during the audit to enforce the "Air-Gapped" constraint.

### 2. Hash Compliance Check
*   **Prohibited:** `blake3` — constitutionally banned under Article IX.3.
*   **Required:** `sha3` (SHA-3-256, NIST FIPS 202).
*   **Code Snippet:** Add this to the agent's verification script to catch violations:
    ```rust
    // Pseudo-code for agent verification
    if file_path.contains("compiler.rs") || file_path.contains("crystal.rs") {
        if hash_function.is_blake3() {
            report_critical("Blake3 Integrity Violation — replace with SHA-3-256 per Article IX.3");
        }
    }
    // General scan: flag any blake3 import or usage across all crates
    if source.contains("blake3") {
        report_critical("Prohibited hash function detected: blake3");
    }
    ```

### 3. Knowledge Base Integration
*   Once the audit is complete, feed the **JSON Deliverable** into the **Knowledge Base Construction Prompt** to archive the findings.

### 4. Automation Pipeline
*   This file is saved as `audit_prompt_v7.md` at the workspace root.
*   Wrap in a CI script (e.g., `run_audit.sh`) that triggers on every `git push` to the `main` branch.

---

**Status:** Ready for Local Agent Execution.
**Version:** 7.0.0
**Last Updated:** 2026-04-11
**Constitutional Authority:** BSM-C v7.0.0 — Article IX.3 (SHA-3-256 mandate), Article V (Data Sovereignty)
