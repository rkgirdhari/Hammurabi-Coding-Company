// Step 2 — Secure Secrets (OS Store)
// Why keyring-rs: cross-platform abstraction over OS Secret Store
//   (Windows Credential Locker, macOS Keychain, Linux Secret Service / pass).
// Production: all secrets loaded from OS store.
// Dev fallback: .env allowed only if AUTARCH_BUILD_TARGET=dev.
// Article V.1 — "Production secrets shall be stored in the OS Secret Store."

use keyring::Entry;
use crate::error::SovereignError;
use zeroize::Zeroize;

const SERVICE_NAME: &str = "autarch-os";

/// OS-backed secret loader.
/// In production: reads from OS keyring only.
/// In dev (AUTARCH_BUILD_TARGET=dev): falls back to environment variables.
pub struct SecretLoader {
    mode: BuildMode,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum BuildMode {
    Production,
    Development,
}

impl SecretLoader {
    pub fn new() -> Self {
        let mode = match std::env::var("AUTARCH_BUILD_TARGET").as_deref() {
            Ok("dev") | Ok("local") => BuildMode::Development,
            _ => BuildMode::Production,
        };
        Self { mode }
    }

    /// Load a secret by key name.
    /// Production: OS keyring only.
    /// Dev: OS keyring → env var fallback.
    pub fn get(&self, key: &str) -> Result<Secret, SovereignError> {
        match self.mode {
            BuildMode::Production => self.load_from_keyring(key),
            BuildMode::Development => {
                self.load_from_keyring(key).or_else(|_| self.load_from_env(key))
            }
        }
    }

    fn load_from_keyring(&self, key: &str) -> Result<Secret, SovereignError> {
        let entry = Entry::new(SERVICE_NAME, key).map_err(|e|
            SovereignError::SecretStoreUnavailable(e.to_string())
        )?;

        entry
            .get_password()
            .map(|s| Secret(s.into_bytes()))
            .map_err(|_| SovereignError::SecretNotFound {
                service: SERVICE_NAME.to_string(),
                key: key.to_string(),
            })
    }

    fn load_from_env(&self, key: &str) -> Result<Secret, SovereignError> {
        std::env
            ::var(key)
            .map(|s| {
                tracing::warn!(
                    "Secret '{}' loaded from environment variable (dev mode only). \
                     Article V.1 requires OS keyring in production.",
                    key
                );
                Secret(s.into_bytes())
            })
            .map_err(|_| SovereignError::SecretNotFound {
                service: "environment".to_string(),
                key: key.to_string(),
            })
    }

    /// Store a secret in the OS keyring.
    pub fn set(&self, key: &str, mut value: Secret) -> Result<(), SovereignError> {
        let entry = Entry::new(SERVICE_NAME, key).map_err(|e|
            SovereignError::SecretStoreUnavailable(e.to_string())
        )?;

        let s = String::from_utf8_lossy(&value.0).to_string();
        let result = entry
            .set_password(&s)
            .map_err(|e| SovereignError::SecretStoreUnavailable(e.to_string()));

        value.0.zeroize();
        result
    }
}

impl Default for SecretLoader {
    fn default() -> Self {
        Self::new()
    }
}

/// A secret value that is zeroized on drop.
pub struct Secret(Vec<u8>);

impl Secret {
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn as_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.0).ok()
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}
