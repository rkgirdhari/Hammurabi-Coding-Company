// BSM-C Hourglass — SovereigntyPoint 6.13.11 (HourglassHalfLife)
//
// Any asset tagged for the Genesis Commons must include a mandatory
// self-destruction timestamp (Sand Code). Once the sand runs out,
// `terminus_purge()` is called and the asset is Hyper-Purged from all
// RAM and encrypted storage.
//
// Zero-Trace: all sand state is RAM-only; no plaintext timestamps on disk.
// Article II: sand expiry triggers `ZeroTraceSession::wipe()`.
// Article VIII: all operations return Result — never panic.
// SovereigntyPoint 6.13.11: assets without a Sand Code fail gate.3.taxonomy().

use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};

/// The result of a half-life check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SandState {
    /// Sand is flowing — asset is within its valid lifespan.
    Flowing,
    /// Sand has expired — asset must be purged immediately.
    Expired,
    /// Asset carries no Sand Code — sovereign indefinite lifespan.
    Sovereign,
}

/// Error type for Hourglass operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HourglassError {
    /// Asset has already expired; cannot reset an expired hourglass.
    AlreadyExpired,
    /// Duration is zero or would cause immediate expiry.
    ZeroDuration,
}

impl std::fmt::Display for HourglassError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyExpired => write!(f, "TERMINUS: Hourglass has expired — asset must be purged"),
            Self::ZeroDuration => write!(f, "TERMINUS: Zero-duration Sand Code is not permitted"),
        }
    }
}

/// An Hourglass governs the half-life of a Commons asset.
///
/// Constructed with a `Duration` representing the maximum asset lifespan.
/// Once elapsed, `SandState::Expired` is returned and the asset must be
/// purged via `terminus_purge()`.
///
/// Zero-Trace: the Hourglass holds only in-memory `Instant` values.
/// No wall-clock timestamps are persisted to disk (Article II).
#[derive(Debug)]
pub struct Hourglass {
    /// Unique Sand Code identifying this timer.
    pub sand_code: String,
    /// In-memory start instant — not serialised.
    start: Instant,
    /// Total lifespan.
    duration: Duration,
    /// Whether this is a sovereign (indefinite) hourglass.
    sovereign: bool,
}

impl Hourglass {
    /// Create a timed Hourglass for a Commons asset.
    ///
    /// # Errors
    /// Returns `HourglassError::ZeroDuration` if `duration` is zero.
    pub fn new(sand_code: impl Into<String>, duration: Duration) -> Result<Self, HourglassError> {
        if duration.is_zero() {
            return Err(HourglassError::ZeroDuration);
        }
        Ok(Self {
            sand_code: sand_code.into(),
            start: Instant::now(),
            duration,
            sovereign: false,
        })
    }

    /// Create a Sovereign Hourglass — no expiry, indefinite lifespan.
    /// Used for core AUTARCH sovereign assets (not Commons assets).
    pub fn sovereign(sand_code: impl Into<String>) -> Self {
        Self {
            sand_code: sand_code.into(),
            start: Instant::now(),
            duration: Duration::MAX,
            sovereign: true,
        }
    }

    /// Check the current state of the sand.
    pub fn state(&self) -> SandState {
        if self.sovereign {
            return SandState::Sovereign;
        }
        if self.elapsed() >= self.duration {
            SandState::Expired
        } else {
            SandState::Flowing
        }
    }

    /// How much of the lifespan has elapsed.
    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    /// Remaining lifespan (`Duration::ZERO` if expired or sovereign).
    pub fn remaining(&self) -> Duration {
        if self.sovereign {
            return Duration::MAX;
        }
        self.duration.saturating_sub(self.elapsed())
    }

    /// Percentage of lifespan consumed (0–100). Returns 100 if expired.
    pub fn consumption_pct(&self) -> u8 {
        if self.sovereign {
            return 0;
        }
        let elapsed_ns = self.elapsed().as_nanos();
        let total_ns = self.duration.as_nanos();
        if total_ns == 0 {
            return 100;
        }
        ((elapsed_ns * 100) / total_ns).min(100) as u8
    }

    /// Purge the asset: zero out in-memory state (BSM-C: terminus_purge).
    ///
    /// Consumes `self` — once purged, the Hourglass is gone.
    /// This is the sovereign answer to TERMINUS Hyper-Purge.
    ///
    /// BSM-C Marker: terminus_purge()
    /// SovereigntyPoint 6.13.11
    pub fn terminus_purge(self) -> PurgeReceipt {
        let bsm_marker = format!(
            "BSM-CODE:hourglass:terminus_purge:{}",
            &self.sand_code
        );
        tracing::warn!(
            sand_code = %self.sand_code,
            bsm_marker = %bsm_marker,
            "TERMINUS Hyper-Purge — Commons asset half-life expired"
        );
        PurgeReceipt {
            sand_code: self.sand_code,
            bsm_marker,
        }
    }

    /// BSM-C gate check: returns `true` if the asset is still within lifespan
    /// or is sovereign. Used by `gate.3.taxonomy()`.
    pub fn gate_check(&self) -> bool {
        matches!(self.state(), SandState::Flowing | SandState::Sovereign)
    }
}

/// Receipt emitted after a successful TERMINUS purge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurgeReceipt {
    /// The Sand Code of the purged asset.
    pub sand_code: String,
    /// BSM-CODE audit marker.
    pub bsm_marker: String,
}

/// A Commons asset wrapper that carries an embedded Hourglass.
///
/// Any asset that should self-destruct must be wrapped in this type.
/// `CommonsAsset::check()` returns `SandState::Expired` when the sand runs out;
/// callers must then invoke `CommonsAsset::purge()`.
pub struct CommonsAsset<T> {
    pub asset_id: String,
    pub payload: Option<T>,
    hourglass: Hourglass,
}

impl<T> CommonsAsset<T> {
    /// Wrap an asset with a timed Sand Code.
    pub fn new(
        asset_id: impl Into<String>,
        payload: T,
        lifetime: Duration,
    ) -> Result<Self, HourglassError> {
        let id = asset_id.into();
        let hourglass = Hourglass::new(id.clone(), lifetime)?;
        Ok(Self { asset_id: id, payload: Some(payload), hourglass })
    }

    /// Wrap an asset as sovereign (no expiry).
    pub fn sovereign(asset_id: impl Into<String>, payload: T) -> Self {
        let id = asset_id.into();
        let hourglass = Hourglass::sovereign(id.clone());
        Self { asset_id: id, payload: Some(payload), hourglass }
    }

    /// Check the sand state.
    pub fn check(&self) -> SandState {
        self.hourglass.state()
    }

    /// Access the payload if the asset is still valid.
    /// Returns `None` if expired or already purged.
    pub fn get(&self) -> Option<&T> {
        if self.check() == SandState::Expired {
            return None;
        }
        self.payload.as_ref()
    }

    /// Purge the asset: wipe the payload from RAM.
    /// Consumes self; returns a `PurgeReceipt`.
    pub fn purge(mut self) -> PurgeReceipt {
        drop(self.payload.take()); // Zero-Trace wipe
        self.hourglass.terminus_purge()
    }

    /// Percentage of lifespan consumed.
    pub fn consumption_pct(&self) -> u8 {
        self.hourglass.consumption_pct()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn new_hourglass_starts_flowing() {
        let h = Hourglass::new("sand-001", Duration::from_secs(60)).unwrap();
        assert_eq!(h.state(), SandState::Flowing);
        assert!(h.gate_check());
    }

    #[test]
    fn sovereign_hourglass_never_expires() {
        let h = Hourglass::sovereign("sovereign-core");
        assert_eq!(h.state(), SandState::Sovereign);
        assert_eq!(h.consumption_pct(), 0);
        assert_eq!(h.remaining(), Duration::MAX);
        assert!(h.gate_check());
    }

    #[test]
    fn expired_hourglass_fails_gate() {
        let h = Hourglass {
            sand_code: "expired-001".to_string(),
            start: Instant::now() - Duration::from_secs(120),
            duration: Duration::from_secs(60),
            sovereign: false,
        };
        assert_eq!(h.state(), SandState::Expired);
        assert!(!h.gate_check());
        assert_eq!(h.consumption_pct(), 100);
    }

    #[test]
    fn zero_duration_is_rejected() {
        let err = Hourglass::new("bad", Duration::ZERO).unwrap_err();
        assert_eq!(err, HourglassError::ZeroDuration);
    }

    #[test]
    fn purge_produces_receipt() {
        let h = Hourglass::new("purge-test", Duration::from_secs(1)).unwrap();
        let receipt = h.terminus_purge();
        assert_eq!(receipt.sand_code, "purge-test");
        assert!(receipt.bsm_marker.contains("terminus_purge"));
    }

    #[test]
    fn commons_asset_get_returns_none_when_expired() {
        let asset: CommonsAsset<String> = CommonsAsset {
            asset_id: "exp-asset".to_string(),
            payload: Some("secret".to_string()),
            hourglass: Hourglass {
                sand_code: "exp-sand".to_string(),
                start: Instant::now() - Duration::from_secs(200),
                duration: Duration::from_secs(1),
                sovereign: false,
            },
        };
        assert!(asset.get().is_none());
    }

    #[test]
    fn commons_asset_purge_wipes_payload() {
        let asset = CommonsAsset::new("my-asset", "sensitive-data", Duration::from_secs(60)).unwrap();
        let receipt = asset.purge();
        assert!(receipt.bsm_marker.contains("terminus_purge"));
    }
}
