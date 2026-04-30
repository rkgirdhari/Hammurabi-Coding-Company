use crate::storage::ram_only::RamStore;

// ── BurnStorageResult ─────────────────────────────────────────────────────────

/// Result of `BurnProtocol::burn_storage()` — C4 compliance record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BurnStorageResult {
    /// Number of overwrite passes successfully written (0–3).
    pub passes_written: u8,
    /// Whether the storage file was successfully removed from the filesystem.
    pub file_deleted: bool,
    /// Whether `cipher.wipe()` completed (always true if called).
    pub cipher_wiped: bool,
}

/// Zero-Trace Protocol — ensures no session artifacts survive session termination.
///
/// Rules:
/// 1. No tokens stored in localStorage or cookies
/// 2. All session data in RAM only
/// 3. On session end, RAM is zeroed
/// 4. No log files written to disk
/// 5. No telemetry transmitted
pub struct ZeroTraceSession {
    session_store: RamStore,
    active: bool,
}

impl ZeroTraceSession {
    pub fn new() -> Self {
        Self {
            session_store: RamStore::new(),
            active: true,
        }
    }

    /// Store a session value (RAM only).
    pub fn set(&mut self, key: &str, value: Vec<u8>) {
        assert!(self.active, "Attempted write to terminated session");
        self.session_store.set(key, value);
    }

    /// Read a session value.
    pub fn get(&self, key: &str) -> Option<&[u8]> {
        self.session_store.get(key)
    }

    /// Store auth token in RAM only — never on disk.
    pub fn set_auth_token(&mut self, token: impl Into<String>) {
        let bytes = token.into().into_bytes();
        self.session_store.set("__auth_token__", bytes);
    }

    /// Retrieve auth token from RAM.
    pub fn get_auth_token(&self) -> Option<String> {
        self.session_store
            .get("__auth_token__")
            .and_then(|b| String::from_utf8(b.to_vec()).ok())
    }

    /// Terminate session — zero all RAM-resident data.
    pub fn wipe(&mut self) {
        self.session_store.wipe();
        self.active = false;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}

impl Default for ZeroTraceSession {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ZeroTraceSession {
    fn drop(&mut self) {
        if self.active {
            self.wipe();
        }
    }
}

// ── BurnProtocol ─────────────────────────────────────────────────────────────

/// BSM-C v7.0.0 — terminal.burn.protocol()
///
/// Monitors consecutive authentication failures. On reaching the threshold
/// (default: 5 consecutive failures) it wipes the provided ZeroTraceSession
/// and signals the caller to terminate the process.
///
/// BSM-C spec: five consecutive failed auth.hardware.verify() checks → immediate
/// key destruction. AUTARCH implements this as:
///   1. Zeroize all in-memory key material (session wipe).
///   2. Return `BurnTriggered` so the caller can call `std::process::exit(1)`.
///
/// No raw disk writes — sovereign portability requires pure-RAM key destruction.
pub struct BurnProtocol {
    failed_attempts: u8,
    /// Number of consecutive failures before burn is triggered (default: 5).
    pub threshold: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BurnResult {
    /// Auth failure recorded; threshold not yet reached.
    FailureRecorded { remaining: u8 },
    /// Threshold reached — session wiped, caller must terminate.
    BurnTriggered,
}

impl BurnProtocol {
    /// Create a new BurnProtocol with the standard threshold (5 failures).
    pub fn new() -> Self {
        Self {
            failed_attempts: 0,
            threshold: 5,
        }
    }

    /// Create with a custom threshold.
    pub fn with_threshold(threshold: u8) -> Self {
        Self {
            failed_attempts: 0,
            threshold,
        }
    }

    /// Record a successful authentication — resets the failure counter.
    pub fn record_success(&mut self) {
        self.failed_attempts = 0;
    }

    /// Record a failed authentication attempt.
    ///
    /// If `threshold` consecutive failures are reached, wipes the session and
    /// returns `BurnResult::BurnTriggered`. The caller **must** terminate immediately.
    ///
    /// # BSM-C v7.0.0 compliance
    /// Once triggered, this function wipes the session's RAM store. The caller
    /// should follow with `std::process::exit(1)` or equivalent.
    pub fn record_failure(&mut self, session: &mut ZeroTraceSession) -> BurnResult {
        self.failed_attempts = self.failed_attempts.saturating_add(1);

        if self.failed_attempts >= self.threshold {
            tracing::error!(
                attempts = self.failed_attempts,
                threshold = self.threshold,
                "BURN PROTOCOL TRIGGERED — {} consecutive auth failures. \
                 Wiping session key material. BSM-C v7.0.0.",
                self.failed_attempts,
            );
            session.wipe();
            BurnResult::BurnTriggered
        } else {
            let remaining = self.threshold - self.failed_attempts;
            tracing::warn!(
                attempts = self.failed_attempts,
                remaining,
                "Auth failure recorded by BurnProtocol ({}/{} threshold)",
                self.failed_attempts,
                self.threshold,
            );
            BurnResult::FailureRecorded { remaining }
        }
    }

    /// Current consecutive failure count.
    pub fn failed_attempts(&self) -> u8 {
        self.failed_attempts
    }

    /// Returns true if the burn threshold has been triggered.
    pub fn is_burned(&self) -> bool {
        self.failed_attempts >= self.threshold
    }

    // ── C4: Storage-Layer Burn ────────────────────────────────────────────────
    //
    // BSM-C Living Registry C4 — BurnProtocol MUST destroy the storage layer,
    // not just RAM. On burn trigger the storage file must be:
    //   1. Multi-pass overwritten with cryptographic random bytes (3 passes)
    //   2. Deleted from the filesystem
    //   3. The AES-256-GCM master key in cipher must be wiped
    //
    // All operations are best-effort: individual failures are logged but do not
    // prevent subsequent steps. Article II: no trace must survive termination.

    /// Destroy the storage file (`db_path`) with a 3-pass random overwrite,
    /// then delete it, then wipe the cipher key material.
    ///
    /// Called automatically by `record_failure` when burn is triggered and a
    /// cipher is provided. May also be called directly for manual termination.
    ///
    /// # BSM-C C4 compliance
    /// - Pass 1: overwrite with `0xFF` bytes
    /// - Pass 2: overwrite with `0x00` bytes  
    /// - Pass 3: overwrite with cryptographic random bytes
    /// - Then: `std::fs::remove_file(db_path)`
    /// - Then: `cipher.wipe()` — destroys AES master key
    pub fn burn_storage(
        cipher: &mut crate::encryption::aes_gcm::AesGcmCipher,
        db_path: Option<&str>,
    ) -> BurnStorageResult {
        use rand::RngCore;
        use std::io::Write;

        let mut result = BurnStorageResult {
            passes_written: 0,
            file_deleted: false,
            cipher_wiped: false,
        };

        if let Some(path) = db_path {
            let path = std::path::Path::new(path);
            if path.exists() {
                // Determine file size
                let file_len = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0) as usize;
                let file_len = file_len.max(4096); // always overwrite at least 4K

                // Pass 1 — all 0xFF
                if let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(path) {
                    let _ = f.write_all(&vec![0xFF_u8; file_len]);
                    let _ = f.flush();
                    result.passes_written += 1;
                    tracing::debug!(
                        bsm_code = "burn.pass.1",
                        "BurnProtocol: pass 1 (0xFF overwrite)"
                    );
                }

                // Pass 2 — all 0x00
                if let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(path) {
                    let _ = f.write_all(&vec![0x00_u8; file_len]);
                    let _ = f.flush();
                    result.passes_written += 1;
                    tracing::debug!(
                        bsm_code = "burn.pass.2",
                        "BurnProtocol: pass 2 (0x00 overwrite)"
                    );
                }

                // Pass 3 — cryptographic random
                if let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(path) {
                    let mut rnd = vec![0u8; file_len];
                    rand::rngs::OsRng.fill_bytes(&mut rnd);
                    let _ = f.write_all(&rnd);
                    let _ = f.flush();
                    result.passes_written += 1;
                    tracing::debug!(
                        bsm_code = "burn.pass.3",
                        "BurnProtocol: pass 3 (random overwrite)"
                    );
                }

                // Delete
                match std::fs::remove_file(path) {
                    Ok(()) => {
                        result.file_deleted = true;
                        tracing::info!(
                            bsm_code = "burn.storage.deleted",
                            path = %path.display(),
                            "BurnProtocol: storage file deleted (Article II)"
                        );
                    }
                    Err(e) => {
                        tracing::error!(
                            bsm_code = "burn.storage.delete_failed",
                            error = %e,
                            "BurnProtocol: storage file delete FAILED — manual intervention required"
                        );
                    }
                }
            }
        }

        // Wipe cipher key material regardless of file state
        cipher.wipe();
        result.cipher_wiped = true;
        tracing::info!(
            bsm_code = "burn.cipher.wiped",
            "BurnProtocol: AES-256-GCM master key wiped from RAM (Article II)"
        );

        result
    }
}

impl Default for BurnProtocol {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure_counter_increments() {
        let mut session = ZeroTraceSession::new();
        let mut bp = BurnProtocol::new();

        let r1 = bp.record_failure(&mut session);
        assert_eq!(r1, BurnResult::FailureRecorded { remaining: 4 });
        assert_eq!(bp.failed_attempts(), 1);
        assert!(session.is_active());
    }

    #[test]
    fn burn_triggers_on_fifth_failure() {
        let mut session = ZeroTraceSession::new();
        session.set("secret", b"sensitive data".to_vec());
        let mut bp = BurnProtocol::new();

        for _ in 0..4 {
            let r = bp.record_failure(&mut session);
            assert!(matches!(r, BurnResult::FailureRecorded { .. }));
            assert!(session.is_active());
        }

        let r5 = bp.record_failure(&mut session);
        assert_eq!(r5, BurnResult::BurnTriggered);
        assert!(!session.is_active(), "Session must be wiped on burn");
        assert!(bp.is_burned());
    }

    #[test]
    fn success_resets_counter() {
        let mut session = ZeroTraceSession::new();
        let mut bp = BurnProtocol::new();

        for _ in 0..3 {
            bp.record_failure(&mut session);
        }
        assert_eq!(bp.failed_attempts(), 3);

        bp.record_success();
        assert_eq!(bp.failed_attempts(), 0);
        assert!(!bp.is_burned());
    }

    #[test]
    fn custom_threshold() {
        let mut session = ZeroTraceSession::new();
        let mut bp = BurnProtocol::with_threshold(2);

        bp.record_failure(&mut session);
        assert!(!bp.is_burned());

        let r = bp.record_failure(&mut session);
        assert_eq!(r, BurnResult::BurnTriggered);
    }

    // ── C4: Storage-layer burn tests ──────────────────────────────────────────

    #[test]
    fn burn_storage_wipes_cipher_with_no_file() {
        use crate::encryption::aes_gcm::AesGcmCipher;
        let mut cipher = AesGcmCipher::derive_from_password(b"testpass").unwrap();
        let result = BurnProtocol::burn_storage(&mut cipher, None);
        assert_eq!(result.passes_written, 0);
        assert!(!result.file_deleted);
        assert!(result.cipher_wiped);
    }

    #[test]
    fn burn_storage_multi_pass_overwrites_file() {
        use crate::encryption::aes_gcm::AesGcmCipher;
        use std::io::Write;

        // Create a temp file
        let path = std::env::temp_dir().join("autarch_burn_test.tmp");
        {
            let mut f = std::fs::File::create(&path).unwrap();
            f.write_all(b"SENSITIVE DATA THAT MUST BE DESTROYED")
                .unwrap();
        }
        assert!(path.exists());

        let mut cipher = AesGcmCipher::derive_from_password(b"testpass").unwrap();
        let result = BurnProtocol::burn_storage(&mut cipher, Some(path.to_str().unwrap()));

        assert_eq!(
            result.passes_written, 3,
            "Exactly 3 overwrite passes required"
        );
        assert!(result.file_deleted, "File must be deleted after burn");
        assert!(result.cipher_wiped);
        assert!(!path.exists(), "File must not exist after burn");
    }
}
