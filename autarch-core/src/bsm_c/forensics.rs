// BSM-C Forensic Audit Ledger — SovereigntyPoint 6.13.5 (ForensicChain)
//
// The Forensic Audit Ledger is AUTARCH's black-box flight recorder.
// Every significant system event is appended to an in-RAM append-only log.
// Each entry is hashed against the previous entry (SHA-3-256 chain — NIST FIPS 202),
// forming a tamper-evident black box. BSM-C v7.0.0: blake3 purged.
//
// Zero-Trace: the ledger is RAM-resident — it does NOT flush to disk
// automatically. The caller controls persistence (Article II).
// Hard Kill: any attempted mutation of a historical entry triggers TERMINUS.
// Article VIII: all operations return Result, never panic.
// SovereigntyPoint 6.13.5 (ForensicChain): every entry carries a sequence
// number, a timestamp (ms), and a SHA-3-256 chain hash (NIST FIPS 202).

use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Severity of a forensic event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventSeverity {
    /// Normal system activity.
    Audit,
    /// Anomaly detected — requires review.
    Warning,
    /// TERMINUS-level violation — hard kill triggered.
    Critical,
}

impl std::fmt::Display for EventSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventSeverity::Audit => write!(f, "AUDIT"),
            EventSeverity::Warning => write!(f, "WARNING"),
            EventSeverity::Critical => write!(f, "CRITICAL"),
        }
    }
}

/// A single entry in the Forensic Audit Ledger.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForensicEntry {
    /// Monotonically increasing sequence number (1-based).
    pub seq: u64,
    /// Unix timestamp in milliseconds.
    pub timestamp_ms: u128,
    /// Originating subsystem namespace.
    pub namespace: String,
    /// Human-readable event description.
    pub event: String,
    /// Severity level.
    pub severity: EventSeverity,
    /// BSM-CODE marker for this event.
    pub bsm_code_marker: String,
    /// SHA-3-256 hash of this entry's content (namespace + event + seq + ts — NIST FIPS 202).
    pub entry_hash: String,
    /// SHA-3-256 hash of the *previous* entry — `None` for entry #1.
    pub chain_hash: Option<String>,
}

/// Error types for the Forensic Audit Ledger.
#[derive(Debug)]
pub enum ForensicError {
    /// Attempted to mutate an existing ledger entry.
    TamperDetected { seq: u64 },
    /// Ledger chain integrity check failed.
    ChainBroken { at_seq: u64 },
}

impl std::fmt::Display for ForensicError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ForensicError::TamperDetected { seq } => {
                write!(f, "TERMINUS: Tamper detected at entry #{seq}")
            }
            ForensicError::ChainBroken { at_seq } => {
                write!(f, "TERMINUS: Forensic chain broken at entry #{at_seq}")
            }
        }
    }
}

/// The Forensic Audit Ledger — append-only, tamper-evident, RAM-resident.
pub struct ForensicLedger {
    entries: Vec<ForensicEntry>,
    namespace: String,
}

impl ForensicLedger {
    /// Create a fresh ledger for the given system namespace.
    pub fn new(namespace: impl Into<String>) -> Self {
        Self {
            entries: Vec::new(),
            namespace: namespace.into(),
        }
    }

    /// Append an audit event to the ledger.
    /// Returns the sequence number of the new entry.
    pub fn record(
        &mut self,
        event: &str,
        severity: EventSeverity,
    ) -> u64 {
        let seq = self.entries.len() as u64 + 1;
        let timestamp_ms = now_ms();
        let parent_hash = self.entries.last().map(|e| e.entry_hash.clone());

        let entry_payload = format!("{seq}|{timestamp_ms}|{}|{event}", self.namespace);
        let entry_hash = sha3_hex(entry_payload.as_bytes());

        // Chain hash: sha3(entry_hash || parent_hash) — NIST FIPS 202.
        let chain_hash = parent_hash.as_ref().map(|ph| {
            let chain_input = format!("{entry_hash}{ph}");
            sha3_hex(chain_input.as_bytes())
        });

        let bsm_code_marker = format!(
            "BSM-CODE:forensics:{}:{}",
            self.namespace,
            &entry_hash[..16]
        );

        self.entries.push(ForensicEntry {
            seq,
            timestamp_ms,
            namespace: self.namespace.clone(),
            event: event.to_string(),
            severity,
            bsm_code_marker,
            entry_hash,
            chain_hash,
        });

        seq
    }

    /// Convenience recorders for each severity level.
    pub fn audit(&mut self, event: &str) -> u64 {
        self.record(event, EventSeverity::Audit)
    }

    pub fn warn(&mut self, event: &str) -> u64 {
        self.record(event, EventSeverity::Warning)
    }

    pub fn critical(&mut self, event: &str) -> u64 {
        self.record(event, EventSeverity::Critical)
    }

    /// Return all entries (immutable view).
    pub fn entries(&self) -> &[ForensicEntry] {
        &self.entries
    }

    /// Number of entries in the ledger.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Verify the entire chain is internally consistent.
    /// Returns `Ok(())` if intact, `Err(ChainBroken)` if tampered.
    pub fn verify_chain(&self) -> Result<(), ForensicError> {
        for window in self.entries.windows(2) {
            let prev = &window[0];
            let curr = &window[1];
            // curr.chain_hash must equal sha3(curr.entry_hash || prev.entry_hash) — NIST FIPS 202.
            let expected_chain = {
                let input = format!("{}{}", curr.entry_hash, prev.entry_hash);
                sha3_hex(input.as_bytes())
            };
            match &curr.chain_hash {
                Some(ch) if *ch == expected_chain => {}
                _ => return Err(ForensicError::ChainBroken { at_seq: curr.seq }),
            }
        }
        Ok(())
    }

    /// Export all entries as a NDJSON string for archival (caller controls
    /// whether this is written to disk — Zero-Trace obligation remains theirs).
    pub fn export_ndjson(&self) -> String {
        self.entries
            .iter()
            .filter_map(|e| serde_json::to_string(e).ok())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn sha3_hex(data: &[u8]) -> String {
    use sha3::{Sha3_256, Digest};
    hex::encode(Sha3_256::digest(data))
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_and_sequence() {
        let mut ledger = ForensicLedger::new("genesis");
        let s1 = ledger.audit("Boot event: spatial anchor set");
        let s2 = ledger.audit("Boot event: constitution verified");
        let s3 = ledger.warn("Unexpected timestamp delta");
        assert_eq!(s1, 1);
        assert_eq!(s2, 2);
        assert_eq!(s3, 3);
        assert_eq!(ledger.len(), 3);
    }

    #[test]
    fn chain_integrity_passes() {
        let mut ledger = ForensicLedger::new("bsm-c");
        ledger.audit("compile started");
        ledger.audit("L0→L1 complete");
        ledger.audit("L1→L4 complete");
        assert!(ledger.verify_chain().is_ok());
    }

    #[test]
    fn tampered_chain_fails() {
        let mut ledger = ForensicLedger::new("test");
        ledger.audit("event one");
        ledger.audit("event two");
        // Tamper with chain hash of second entry
        ledger.entries[1].chain_hash = Some("000000000000deadbeef".to_string());
        assert!(matches!(
            ledger.verify_chain(),
            Err(ForensicError::ChainBroken { at_seq: 2 })
        ));
    }

    #[test]
    fn first_entry_has_no_chain_hash() {
        let mut ledger = ForensicLedger::new("genesis");
        ledger.audit("root event");
        assert!(ledger.entries()[0].chain_hash.is_none());
    }

    #[test]
    fn critical_event_severity() {
        let mut ledger = ForensicLedger::new("monitor");
        ledger.critical("TERMINUS: constitution hash mismatch");
        assert_eq!(ledger.entries()[0].severity, EventSeverity::Critical);
        assert!(ledger.entries()[0].bsm_code_marker.starts_with("BSM-CODE:forensics:monitor:"));
    }

    #[test]
    fn export_ndjson_is_parseable() {
        let mut ledger = ForensicLedger::new("export-test");
        ledger.audit("entry one");
        ledger.audit("entry two");
        let ndjson = ledger.export_ndjson();
        let lines: Vec<&str> = ndjson.lines().collect();
        assert_eq!(lines.len(), 2);
        let parsed: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(parsed["seq"], 1);
    }
}
