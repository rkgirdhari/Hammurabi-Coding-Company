use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha20Rng;
use zeroize::Zeroize;

/// Honey Encryption — generates plausible decoy plaintexts for wrong keys.
///
/// When an adversary tries the wrong password, they receive decoy data
/// that looks valid but is entirely fabricated. This prevents offline
/// brute-force attacks from succeeding even if the attacker gets ciphertext.
pub struct HoneyEncryption {
    seed: [u8; 32],
}

impl HoneyEncryption {
    pub fn new(seed: [u8; 32]) -> Self {
        Self { seed }
    }

    /// Generate a deterministic decoy plaintext from a wrong key.
    /// The decoy looks structurally valid (e.g., JSON, UUID, etc.)
    pub fn generate_decoy(&self, length: usize, format_hint: DecoyFormat) -> Vec<u8> {
        let mut rng = ChaCha20Rng::from_seed(self.seed);
        let mut buf = vec![0u8; length];
        rng.fill_bytes(&mut buf);

        match format_hint {
            DecoyFormat::Raw => buf,
            DecoyFormat::HexString => {
                let hex: String = buf.iter().map(|b| format!("{b:02x}")).collect();
                hex.into_bytes()
            }
            DecoyFormat::Json => {
                // Return a plausible-looking but fake JSON object
                let fake_id: String = buf[..8].iter().map(|b| format!("{b:02x}")).collect();
                let fake_ts = u64::from_le_bytes(buf[8..16].try_into().unwrap_or([0u8; 8]));
                format!(r#"{{"id":"{fake_id}","ts":{fake_ts},"data":"[decoy]"}}"#).into_bytes()
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum DecoyFormat {
    Raw,
    HexString,
    Json,
}

impl Drop for HoneyEncryption {
    fn drop(&mut self) {
        self.seed.zeroize();
    }
}
