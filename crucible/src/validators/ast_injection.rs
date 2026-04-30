use anyhow::Result;
use regex::Regex;

/// AST injection validator — detects patterns that could indicate
/// code injection via proc-macro or build script manipulation.
#[allow(dead_code)]
pub struct AstInjectionValidator;

impl AstInjectionValidator {
    pub fn new() -> Self {
        Self
    }

    pub fn validate(&self, content: &str, file: &str) -> Result<Vec<String>> {
        let mut findings = Vec::new();

        // Suspicious build.rs patterns
        let build_script_exec = Regex::new(r"std::process::Command::new")?;
        let network_in_build = Regex::new(r"reqwest|ureq|curl")?;

        if file.ends_with("build.rs") {
            if build_script_exec.is_match(content) {
                findings.push(format!("{file}: build.rs executes shell commands — verify supply chain integrity"));
            }
            if network_in_build.is_match(content) {
                findings.push(format!("{file}: build.rs makes network requests — potential supply chain attack vector"));
            }
        }

        // Proc-macro injection patterns
        let token_stream_exec = Regex::new(r"TokenStream.*Command|Command.*TokenStream")?;
        if token_stream_exec.is_match(content) {
            findings.push(format!("{file}: Potential proc-macro executing shell commands — review carefully"));
        }

        Ok(findings)
    }
}

impl Default for AstInjectionValidator {
    fn default() -> Self {
        Self::new()
    }
}
