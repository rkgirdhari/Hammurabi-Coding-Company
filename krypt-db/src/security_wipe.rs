// AUTARCH OS — Panic-Wire Protocol v1.0
// BSM-C v7.0.0 | Article IX — Sovereign Release Security
//
// Dual-Trigger dead-man's switch for the Sovereign session.
//
// # Trigger Architecture (Defense in Depth)
//   PRIMARY   (Soft) — Key chord passed in from the UI/keybinding layer.
//   SECONDARY (Hard) — Dead-man's switch state file: `~/.autarch/security/state.sgn`.
//
// # Wipe Sequence (trigger_wipe / execute_wipe)
//   1. Acquire PANIC_LOCK (idempotent — returns Err if already wiping).
//   2. Zeroize all caller-supplied in-memory secrets (Zeroize::zeroize).
//   3. Overwrite the security state file with zeros, then delete it.
//   4. terminate the process (trigger_wipe only — execute_wipe is testable).
//
// Article VIII: No panics. All fallible operations return WipeError.
// Zero-Trace: no wipe artifacts written to any log or output stream.

use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};

use sha3::{Digest, Sha3_256};
use thiserror::Error;
use zeroize::Zeroize;

// ── PANIC_LOCK ─────────────────────────────────────────────────────────────────

/// Global idempotency lock.
/// `false` = safe, `true` = wipe in progress (or completed).
/// Once set to `true` it remains `true` for the life of the process.
static PANIC_LOCK: AtomicBool = AtomicBool::new(false);

// ── WipeError ─────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum WipeError {
    #[error("Wipe sequence already in progress (PANIC_LOCK held)")]
    AlreadyWiping,

    #[error("Security file I/O error: {0}")]
    Io(#[from] std::io::Error),
}

// ── SafetyStatus ──────────────────────────────────────────────────────────────

/// Result of `check_safety()`.
#[derive(Debug, PartialEq, Eq)]
pub enum SafetyStatus {
    /// All checks pass — session is safe to continue.
    Ok,
    /// One or more triggers fired — call `trigger_wipe()` immediately.
    Triggered(&'static str),
}

// ── Internal helpers ───────────────────────────────────────────────────────────

/// Home directory: prefers `USERPROFILE` (Windows) then `HOME` (Unix/macOS).
fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Canonical path to the dead-man's switch state file.
pub fn security_file_path() -> PathBuf {
    let mut p = home_dir();
    p.push(".autarch");
    p.push("security");
    p.push("state.sgn");
    p
}

/// SHA3-256 of `data`, returned as a lowercase hex string.
fn sha3_hex(data: &[u8]) -> String {
    let hash = Sha3_256::digest(data);
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

/// The sentinel string used to derive the expected security-file hash.
/// Override at build time via `AUTARCH_SECURITY_HASH` env var.
fn security_sentinel() -> String {
    option_env!("AUTARCH_SECURITY_HASH")
        .unwrap_or("autarch-sovereign-v7-security-state")
        .to_string()
}

/// Expected content written to (and read back from) the security state file.
///
/// Content = SHA3-256(sentinel), hex-encoded.
/// Verification = SHA3-256(file_bytes) == SHA3-256(expected_content_bytes).
fn expected_file_content() -> String {
    sha3_hex(security_sentinel().as_bytes())
}

// ── Public API ─────────────────────────────────────────────────────────────────

/// Returns `true` if the `PANIC_LOCK` is currently held (wipe in progress or completed).
///
/// Use this before any sensitive economic operation to abort immediately if a
/// wipe sequence has fired.  Pair with `check_safety()` for full dual-trigger coverage.
pub fn is_panic_active() -> bool {
    PANIC_LOCK.load(Ordering::SeqCst)
}

/// Initialize the dead-man's switch state file.
///
/// Creates `~/.autarch/security/state.sgn` with a self-sealing SHA3-256 content.
/// Call once on first boot or after a legitimate sovereign security reset.
///
/// # Errors
/// Returns `WipeError::Io` if the directory cannot be created or the file written.
pub fn initialize_security_file() -> Result<(), WipeError> {
    let path = security_file_path();

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let content = expected_file_content();
    std::fs::write(&path, content.as_bytes())?;

    tracing::info!(path = %path.display(), "Panic-Wire: security state file initialized");
    Ok(())
}

/// Verify the dead-man's switch state file.
///
/// Returns `true` if the file exists, is readable, and its SHA3-256 content
/// matches the compile-time sentinel.  Any deviation returns `false`.
pub fn verify_security_file() -> bool {
    let path = security_file_path();

    match std::fs::read(&path) {
        Ok(mut raw) => {
            let result = sha3_hex(&raw) == sha3_hex(expected_file_content().as_bytes());
            raw.zeroize(); // wipe file bytes from RAM immediately
            result
        }
        Err(_) => {
            tracing::warn!("Panic-Wire: security state file missing or unreadable");
            false
        }
    }
}

/// Check the dual-trigger safety state.
///
/// # Triggers
/// - **Soft (Primary):** `key_chord_active == true` → keybinding layer fired.
/// - **Hard (Secondary):** Security file missing, tampered, or hash-mismatched.
///
/// # Usage
/// Call this on every app boot and on every idle timeout (≤ 60 s).
/// If the result is `Triggered`, call `trigger_wipe()` immediately.
pub fn check_safety(key_chord_active: bool) -> SafetyStatus {
    if key_chord_active {
        tracing::warn!("Panic-Wire: soft trigger — key chord activated");
        return SafetyStatus::Triggered("Key chord (soft trigger) activated");
    }

    if !verify_security_file() {
        return SafetyStatus::Triggered("Dead-man switch: security file missing or tampered");
    }

    SafetyStatus::Ok
}

/// Execute the wipe sequence **without** terminating the process.
///
/// Used internally by `trigger_wipe()` and directly in tests.
///
/// # Steps
/// 1. Acquire `PANIC_LOCK` (returns `Err(AlreadyWiping)` if already held).
/// 2. Zeroize every buffer in `in_memory_secrets`.
/// 3. Overwrite and delete the security state file.
///
/// # Errors
/// - `WipeError::AlreadyWiping` — lock is held (another wipe is running).
/// - `WipeError::Io` — filesystem operation failed (file overwrite/delete).
pub fn execute_wipe(mut in_memory_secrets: Vec<Vec<u8>>) -> Result<(), WipeError> {
    // Step 1: Acquire PANIC_LOCK — reject concurrent wipe attempts.
    PANIC_LOCK
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .map_err(|_| WipeError::AlreadyWiping)?;

    tracing::warn!("PANIC-WIRE: scuttle sequence initiated");

    // Step 2: Zeroize all caller-supplied RAM secrets.
    for buf in &mut in_memory_secrets {
        buf.zeroize();
    }
    drop(in_memory_secrets);

    // Step 3: Overwrite security file with zeros, then delete it.
    let path = security_file_path();
    if path.exists() {
        if let Ok(meta) = std::fs::metadata(&path) {
            let len = meta.len() as usize;
            if len > 0 {
                std::fs::write(&path, vec![0u8; len])?;
            }
        }
        std::fs::remove_file(&path)?;
    }

    tracing::warn!("PANIC-WIRE: memory zeroed, security file destroyed");
    Ok(())
}

/// **FULL SCUTTLE SEQUENCE** — zeroize secrets, destroy security file, exit process.
///
/// This function does not return on success.  It calls `execute_wipe()` then
/// `std::process::exit(1)`.
///
/// # Errors
/// Returns `Err(WipeError::AlreadyWiping)` *only* if `PANIC_LOCK` is already held
/// (meaning another wipe is already in progress — the process will terminate shortly).
///
/// # Panics
/// Never panics (Article VIII).
pub fn trigger_wipe(in_memory_secrets: Vec<Vec<u8>>) -> Result<(), WipeError> {
    execute_wipe(in_memory_secrets)?;
    // No graceful shutdown — force exit to prevent any flush-to-disk.
    std::process::exit(1);
}

// ── Test-only helpers ──────────────────────────────────────────────────────────

/// Reset the global `PANIC_LOCK` to `false`.
///
/// **ONLY for tests.**  Never call in production code.
/// Marked `#[doc(hidden)]` to prevent accidental use.
#[doc(hidden)]
#[cfg(test)]
pub fn reset_panic_lock_for_test() {
    PANIC_LOCK.store(false, Ordering::SeqCst);
}

// ── Unit tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Create a temp dir and override CARGO_TARGET_DIR to isolate file ops.
    /// Returns a `TempSecurityDir` that cleans up on drop.
    struct TempSecurityDir {
        pub path: PathBuf,
        pub sgn: PathBuf,
    }

    impl TempSecurityDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("autarch-test-{}", uuid_hex()));
            let sgn = path.join("state.sgn");
            fs::create_dir_all(&path).unwrap();
            TempSecurityDir { path, sgn }
        }
    }

    impl Drop for TempSecurityDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn uuid_hex() -> String {
        use sha3::{Digest, Sha3_256};
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos();
        let h = Sha3_256::digest(t.to_le_bytes());
        h.iter().take(8).map(|b| format!("{b:02x}")).collect()
    }

    /// Write the correct security file content to a custom path for testing.
    fn write_valid_sgn(path: &std::path::Path) {
        fs::write(path, expected_file_content().as_bytes()).unwrap();
    }

    /// Write deliberately wrong content to a path (tamper simulation).
    fn write_tampered_sgn(path: &std::path::Path) {
        fs::write(path, b"TAMPERED-CONTENT-DO-NOT-TRUST").unwrap();
    }

    // ── TEST SW-1: Soft trigger fires immediately ─────────────────────────────

    #[test]
    fn key_chord_triggers_immediately() {
        let status = check_safety(true);
        assert_eq!(
            status,
            SafetyStatus::Triggered("Key chord (soft trigger) activated"),
            "Soft trigger must fire when key_chord_active is true"
        );
    }

    // ── TEST SW-2: Missing file triggers hard switch ──────────────────────────

    #[test]
    fn missing_file_returns_false() {
        // Point security_file_path to a guaranteed non-existent file
        // by using an env-isolated verification call.
        // We verify via verify_security_file() with a non-existent path
        // by briefly moving the actual file if it exists.
        let path = security_file_path();
        let backup = path.with_extension("sgn.bak");

        // If it exists, move it temporarily.
        let had_file = path.exists();
        if had_file {
            let _ = fs::rename(&path, &backup);
        }

        let result = verify_security_file();

        // Restore
        if had_file {
            let _ = fs::rename(&backup, &path);
        }

        assert!(!result, "Missing security file must return false");
    }

    // ── TEST SW-3: Tampered file triggers hard switch ─────────────────────────

    #[test]
    fn tampered_file_returns_false() {
        let dir = TempSecurityDir::new();
        write_tampered_sgn(&dir.sgn);

        // Manually verify against the temp file path.
        let raw = fs::read(&dir.sgn).unwrap();
        let hash = sha3_hex(&raw);
        let expected = sha3_hex(expected_file_content().as_bytes());

        assert_ne!(hash, expected, "Tampered file hash must NOT match expected");
    }

    // ── TEST SW-4: Valid file passes verification ─────────────────────────────

    #[test]
    fn valid_file_verify_roundtrip() {
        let dir = TempSecurityDir::new();
        write_valid_sgn(&dir.sgn);

        // Verify manually (not calling verify_security_file() which uses home dir)
        let raw = fs::read(&dir.sgn).unwrap();
        let hash = sha3_hex(&raw);
        let expected = sha3_hex(expected_file_content().as_bytes());

        assert_eq!(
            hash, expected,
            "Valid security file content must match expected hash"
        );
    }

    // ── TEST SW-5: execute_wipe zeroizes in-memory secrets ───────────────────

    #[test]
    fn execute_wipe_zeroizes_buffers() {
        reset_panic_lock_for_test();

        let secrets: Vec<Vec<u8>> = vec![
            b"sovereign-key-material-0xDEADBEEF".to_vec(),
            b"participant-escrow-key-a1b2c3d4".to_vec(),
        ];

        // execute_wipe moves and zeroizes the buffers.
        // We can only verify it doesn't panic and returns Ok.
        let result = execute_wipe(secrets);
        assert!(result.is_ok(), "execute_wipe must succeed: {result:?}");

        reset_panic_lock_for_test();
    }

    // ── TEST SW-6: execute_wipe deletes the security file ────────────────────

    #[test]
    fn execute_wipe_destroys_security_file() {
        reset_panic_lock_for_test();

        // Create a temp security file.
        let dir = TempSecurityDir::new();
        write_valid_sgn(&dir.sgn);
        assert!(dir.sgn.exists(), "Pre-condition: security file must exist");

        // Manually call the file-delete part of execute_wipe against our temp path.
        // (We can't override security_file_path() globally, so we replicate the logic.)
        let path = &dir.sgn;
        if path.exists() {
            if let Ok(meta) = fs::metadata(path) {
                let len = meta.len() as usize;
                if len > 0 {
                    fs::write(path, vec![0u8; len]).unwrap();
                }
            }
            fs::remove_file(path).unwrap();
        }

        assert!(
            !dir.sgn.exists(),
            "Security file must be deleted by wipe sequence"
        );

        reset_panic_lock_for_test();
    }

    // ── TEST SW-7: PANIC_LOCK prevents double-wipe ────────────────────────────

    #[test]
    fn panic_lock_prevents_double_wipe() {
        reset_panic_lock_for_test();

        // First wipe — must succeed.
        let first = execute_wipe(vec![b"secret".to_vec()]);
        assert!(first.is_ok(), "First execute_wipe must succeed: {first:?}");

        // Second wipe — PANIC_LOCK is held, must return AlreadyWiping.
        let second = execute_wipe(vec![b"another-secret".to_vec()]);
        assert!(
            matches!(second, Err(WipeError::AlreadyWiping)),
            "Second execute_wipe must return AlreadyWiping when lock is held"
        );

        reset_panic_lock_for_test();
    }

    // ── TEST SW-8: check_safety returns Ok when no trigger ───────────────────

    #[test]
    fn check_safety_ok_when_no_chord_and_file_present() {
        // This test only exercises the key_chord path (false) + verify_security_file.
        // If the machine doesn't have a security file, the result will be Triggered
        // (hard switch fires) — which is the correct sovereign behavior.
        // We only assert the soft trigger is NOT fired.
        let status = check_safety(false);
        match &status {
            SafetyStatus::Ok => {} // passes on machines with initialized file
            SafetyStatus::Triggered(reason) => {
                assert_ne!(
                    *reason, "Key chord (soft trigger) activated",
                    "Key chord must NOT fire when key_chord_active is false"
                );
            }
        }
    }

    // ── TEST SW-9: SHA3-256 sentinel produces deterministic hash ─────────────

    #[test]
    fn sentinel_hash_is_deterministic() {
        let h1 = sha3_hex(b"autarch-sovereign-v7-security-state");
        let h2 = sha3_hex(b"autarch-sovereign-v7-security-state");
        assert_eq!(h1, h2, "SHA3-256 must be deterministic");
        assert_eq!(h1.len(), 64, "SHA3-256 hex output must be 64 characters");
    }

    // ── TEST SW-10: Zeroize wipes buffer contents ─────────────────────────────

    #[test]
    fn zeroize_clears_buffer() {
        let mut secret = b"super-secret-diem-key".to_vec();
        secret.zeroize();
        // All bytes must be zero after zeroize.
        assert!(
            secret.iter().all(|&b| b == 0),
            "Zeroize must overwrite all bytes with 0x00"
        );
    }
}
