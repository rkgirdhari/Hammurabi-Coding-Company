use crate::gates::GateResult;
use colored::Colorize;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ValidationReport {
    pub results: Vec<GateResult>,
    pub sovereignty_score: f64,
    pub zero_trace_compliant: bool,
    pub total_violations: usize,
    pub total_warnings: usize,
}

impl ValidationReport {
    pub fn new(results: Vec<GateResult>) -> Self {
        let total = results.len() as f64;
        let passed = results.iter().filter(|r| r.passed).count() as f64;
        let sovereignty_score = if total > 0.0 { (passed / total) * 100.0 } else { 100.0 };
        let zero_trace_compliant = results.iter()
            .filter(|r| r.gate == 9)
            .all(|r| r.passed);
        let total_violations = results.iter().map(|r| r.violations.len()).sum();
        let total_warnings = results.iter().map(|r| r.warnings.len()).sum();

        Self {
            results,
            sovereignty_score,
            zero_trace_compliant,
            total_violations,
            total_warnings,
        }
    }

    pub fn all_passed(&self) -> bool {
        self.results.iter().all(|r| r.passed)
    }

    pub fn print_text(&self) {
        println!("{}", "Nine Gates Results".bright_cyan().bold());
        println!("{}", "─".repeat(50).bright_black());

        for result in &self.results {
            let status = if result.passed {
                "✓ PASS".bright_green().bold()
            } else {
                "✗ FAIL".bright_red().bold()
            };

            println!(
                "  Gate {} — {} {}",
                result.gate.to_string().bright_yellow(),
                result.name.white(),
                status
            );

            for violation in &result.violations {
                let sev = format!("[{:?}]", violation.severity);
                println!(
                    "    {} {} {}",
                    sev.bright_red(),
                    violation.file.bright_black(),
                    violation.message.yellow()
                );
                if let Some(line) = violation.line {
                    println!("    {} line {}", "→".bright_black(), line.to_string().bright_black());
                }
            }

            for warning in &result.warnings {
                println!("    {} {}", "[WARN]".bright_yellow(), warning.bright_black());
            }
        }

        println!("\n{}", "─".repeat(50).bright_black());

        let score_color = if self.sovereignty_score >= 100.0 {
            format!("{:.0}%", self.sovereignty_score).bright_green()
        } else if self.sovereignty_score >= 80.0 {
            format!("{:.0}%", self.sovereignty_score).bright_yellow()
        } else {
            format!("{:.0}%", self.sovereignty_score).bright_red()
        };

        println!(
            "  {} {}",
            "Sovereignty Score:".white().bold(),
            score_color.bold()
        );

        let zt = if self.zero_trace_compliant {
            "COMPLIANT".bright_green().bold()
        } else {
            "VIOLATION DETECTED".bright_red().bold()
        };
        println!("  {} {}", "Zero-Trace:".white().bold(), zt);
        println!("  {} {}", "Violations:".white().bold(), self.total_violations.to_string().bright_red());
        println!("  {} {}", "Warnings:".white().bold(), self.total_warnings.to_string().bright_yellow());

        if self.all_passed() {
            println!("\n{}", "All Nine Gates passed. Sovereignty confirmed.".bright_green().bold());
        } else {
            println!("\n{}", "Validation failed. Resolve violations before proceeding.".bright_red().bold());
        }
        println!();
    }
}
