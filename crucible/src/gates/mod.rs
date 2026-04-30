use anyhow::Result;
use serde::{Deserialize, Serialize};

pub mod gate1_type_safety;
pub mod gate2_security_scan;
pub mod gate3_dependency_integrity;
pub mod gate4_compliance_check;
pub mod gate5_performance_bounds;
pub mod gate6_memory_safety;
pub mod gate7_api_contract;
pub mod gate8_schema_conformance;
pub mod gate9_philosophy;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateResult {
    pub gate: u8,
    pub name: String,
    pub passed: bool,
    pub violations: Vec<Violation>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    pub file: String,
    pub line: Option<usize>,
    pub message: String,
    pub severity: Severity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
}

impl GateResult {
    pub fn pass(gate: u8, name: &str) -> Self {
        Self {
            gate,
            name: name.to_string(),
            passed: true,
            violations: vec![],
            warnings: vec![],
        }
    }

    pub fn fail(gate: u8, name: &str, violations: Vec<Violation>) -> Self {
        Self {
            gate,
            name: name.to_string(),
            passed: false,
            violations,
            warnings: vec![],
        }
    }
}

/// Gate trait — implemented by individual gate validators (Phase II wiring).
#[allow(dead_code)]
pub trait Gate: Send + Sync {
    fn number(&self) -> u8;
    fn name(&self) -> &str;
    fn run(&self, project_path: &str) -> impl std::future::Future<Output = Result<GateResult>> + Send;
}

pub struct GateRunner {
    pub project_path: String,
    pub fail_fast: bool,
}

impl GateRunner {
    pub fn new(project_path: &str, fail_fast: bool) -> Self {
        Self {
            project_path: project_path.to_string(),
            fail_fast,
        }
    }

    pub async fn run_all(&self) -> Result<crate::report::ValidationReport> {
        let mut results: Vec<GateResult> = Vec::new();

        // ── Phase 1: Structural gates — sequential, fail-fast aware ──────────
        //
        // Gate 1 (Type Safety) → Gate 2 (Security Scan) → Gate 3 (Dependency
        // Integrity) form a strict dependency chain: a compromised dependency
        // set makes the analysis gates meaningless, and a security-scan pass on
        // type-unsafe code gives false confidence. Run in order; if fail_fast is
        // set and any gate fails, return early before spending effort on Phase 2.
        //
        // Direct calls (no dynamic dispatch) keep the future Send + 'static —
        // Box<dyn Fn> without an explicit + Send bound would make the future
        // non-Send, breaking use from axum handlers.
        macro_rules! run_phase1 {
            ($fn:expr) => {{
                let result = $fn(self.project_path.clone()).await?;
                let passed = result.passed;
                results.push(result);
                if !passed && self.fail_fast {
                    tracing::warn!(
                        "Phase 1 structural gate failed — aborting validation (fail_fast=true)"
                    );
                    return Ok(crate::report::ValidationReport::new(results));
                }
            }};
        }
        run_phase1!(gate1_type_safety::run);
        run_phase1!(gate2_security_scan::run);
        run_phase1!(gate3_dependency_integrity::run);

        // ── Phase 2: Analysis gates — parallel ───────────────────────────────
        //
        // Gates 4–9 (compliance, performance, memory safety, API contracts,
        // schema conformance, philosophy) are independent analysis passes: each
        // reads the workspace snapshot in isolation with no ordering dependency.
        // Run them concurrently to minimise total validation latency.
        let path = self.project_path.clone();
        let mut set = tokio::task::JoinSet::new();
        set.spawn(gate4_compliance_check::run(path.clone()));
        set.spawn(gate5_performance_bounds::run(path.clone()));
        set.spawn(gate6_memory_safety::run(path.clone()));
        set.spawn(gate7_api_contract::run(path.clone()));
        set.spawn(gate8_schema_conformance::run(path.clone()));
        set.spawn(gate9_philosophy::run(path));

        while let Some(join_result) = set.join_next().await {
            let gate_result = join_result
                .map_err(|e| anyhow::anyhow!("Gate task panicked: {e}"))??;
            results.push(gate_result);
        }

        // Parallel execution yields results out of order — sort by gate number
        // so reports are always presented in canonical 1–9 sequence.
        results.sort_by_key(|r| r.gate);

        Ok(crate::report::ValidationReport::new(results))
    }

    pub async fn run_gate(&self, number: u8) -> Result<GateResult> {
        match number {
            1 => gate1_type_safety::run(self.project_path.clone()).await,
            2 => gate2_security_scan::run(self.project_path.clone()).await,
            3 => gate3_dependency_integrity::run(self.project_path.clone()).await,
            4 => gate4_compliance_check::run(self.project_path.clone()).await,
            5 => gate5_performance_bounds::run(self.project_path.clone()).await,
            6 => gate6_memory_safety::run(self.project_path.clone()).await,
            7 => gate7_api_contract::run(self.project_path.clone()).await,
            8 => gate8_schema_conformance::run(self.project_path.clone()).await,
            9 => gate9_philosophy::run(self.project_path.clone()).await,
            _ => unreachable!("Gate number out of range"),
        }
    }
}
