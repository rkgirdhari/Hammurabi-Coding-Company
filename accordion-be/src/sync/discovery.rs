// BSM-CODE: accordion.crdt.discover()
// Peer discovery — mDNS / WiFi Direct / BLE.
// Phase β: interface and data types defined.
// Phase γ: full mDNS implementation via mdns-sd crate.
// Zero-Trace: peer IDs are session-only, never persisted to disk.

use serde::{Deserialize, Serialize};

/// A discovered peer on the local network or BLE range.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Peer {
    /// Unique peer ID (UUID v4, session-only)
    pub id: String,
    /// Human-readable name (hostname or device name)
    pub name: String,
    /// Discovery method used
    pub transport: Transport,
    /// Peer's Accordion.BE endpoint
    pub endpoint: String,
    /// When this peer was last seen (Unix seconds)
    pub last_seen: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Transport {
    /// Local network via Multicast DNS
    Mdns,
    /// Device-to-device WiFi Direct
    WifiDirect,
    /// Short-range Bluetooth Low Energy
    Ble,
    /// Loopback (for testing)
    Loopback,
}

/// BSM-CODE: accordion.crdt.discover()
/// Peer discovery manager — scans for Accordion.BE peers on available transports.
pub struct DiscoveryManager {
    known_peers: Vec<Peer>,
    local_peer_id: String,
}

impl DiscoveryManager {
    pub fn new(local_peer_id: &str) -> Self {
        Self {
            known_peers: Vec::new(),
            local_peer_id: local_peer_id.to_string(),
        }
    }

    /// Return the list of currently known live peers.
    pub fn peers(&self) -> &[Peer] {
        &self.known_peers
    }

    /// Register a manually known peer (used for loopback testing).
    pub fn add_peer(&mut self, peer: Peer) {
        if peer.id != self.local_peer_id {
            tracing::debug!(
                "accordion.crdt.discover(): found peer '{}' via {:?}",
                peer.name,
                peer.transport
            );
            self.known_peers.push(peer);
        }
    }

    /// Remove a peer that has gone offline.
    pub fn remove_peer(&mut self, peer_id: &str) {
        self.known_peers.retain(|p| p.id != peer_id);
    }

    /// Phase γ: start background mDNS browse for "_accordion._tcp.local."
    /// Currently a no-op stub — mdns-sd integration pending.
    pub async fn start_mdns_browse(&self) {
        tracing::info!(
            "accordion.crdt.discover(): mDNS browse stubbed (Phase γ) — peer_id={}",
            self.local_peer_id
        );
    }

    /// Phase γ: advertise this node on mDNS so peers can discover it.
    pub async fn advertise_mdns(&self, port: u16) {
        tracing::info!(
            "accordion.crdt.discover(): mDNS advertise stubbed (Phase γ) — port={port}"
        );
    }
}
