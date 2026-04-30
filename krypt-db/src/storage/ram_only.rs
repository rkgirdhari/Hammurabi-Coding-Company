use std::collections::HashMap;
use zeroize::Zeroize;

/// RAM-only session storage — no disk writes, no persistence.
/// All data is zeroed on drop. Zero-Trace compliant.
pub struct RamStore {
    data: HashMap<String, Vec<u8>>,
}

impl RamStore {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: impl Into<String>, value: Vec<u8>) {
        self.data.insert(key.into(), value);
    }

    pub fn get(&self, key: &str) -> Option<&[u8]> {
        self.data.get(key).map(|v| v.as_slice())
    }

    pub fn delete(&mut self, key: &str) {
        if let Some(mut v) = self.data.remove(key) {
            v.zeroize();
        }
    }

    /// Wipe all data from memory — call on session end.
    pub fn wipe(&mut self) {
        for v in self.data.values_mut() {
            v.zeroize();
        }
        self.data.clear();
    }
}

impl Default for RamStore {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RamStore {
    fn drop(&mut self) {
        self.wipe();
    }
}
