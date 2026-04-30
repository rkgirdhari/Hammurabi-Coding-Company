// eduba-library/src/providence.rs
// BSM-C Marker: eduba.providence
// Namespace: eduba-library  |  Stage: L1→L2
// AUTARCH Sovereign — Attribution Chain (BSM-C v7.0.0)
//
// Article IX.1 — every code snippet carries sovereign provenance via Merkle proof.
// SHA-3-256 (NIST FIPS 202) is the sole hash algorithm — blake3/sha2 are purged.

use rs_merkle::{MerkleProof, MerkleTree};
use sha3::{Digest, Sha3_256};

use crate::memory::Sha3Hash;

// ── SHA-3-256 Merkle Hasher ───────────────────────────────────────────────────

/// Custom [`rs_merkle::Hasher`] backed by SHA-3-256 (NIST FIPS 202).
///
/// BSM-C v7.0.0: SHA-3 is the sole sovereign hash. This adapter plugs SHA-3
/// into the rs_merkle engine, replacing the sha2-based built-in hasher.
#[derive(Clone)]
pub struct Sha3MerkleHasher;

impl rs_merkle::Hasher for Sha3MerkleHasher {
    type Hash = [u8; 32];

    fn hash(data: &[u8]) -> [u8; 32] {
        sha3_32(data)
    }

    /// Concatenate two hashes and hash the result (standard Merkle construction).
    ///
    /// When `right` is `None` (odd leaf promotion in a balanced tree), the left
    /// hash is duplicated — identical to the Bitcoin/standard Merkle approach.
    fn concat_and_hash(left: &[u8; 32], right: Option<&[u8; 32]>) -> [u8; 32] {
        let mut buf = [0u8; 64];
        buf[..32].copy_from_slice(left);
        buf[32..].copy_from_slice(right.unwrap_or(left));
        sha3_32(&buf)
    }
}

// ── Types ─────────────────────────────────────────────────────────────────────

/// Immutable provenance record for a single code snippet.
#[derive(Debug, Clone)]
pub struct AttributionRecord {
    /// SHA-3-256 hex of the snippet's content (canonical key — matches `SemanticVault` id).
    pub id:           Sha3Hash,
    /// Raw 32-byte content hash stored as the Merkle leaf.
    pub content_hash: [u8; 32],
    /// Human-readable description or function signature.
    pub description:  String,
    /// AUTARCH namespace (e.g. `"krypt-db"`, `"genesis"`).
    pub namespace:    String,
}

/// Merkle inclusion proof for a single snippet.
///
/// Returned by [`AttributionChain::prove()`]. Verify out-of-process with:
/// ```ignore
/// proof.proof.verify(proof.root, &[proof.index], &[leaf_hash], proof.total_leaves)
/// ```
pub struct AttributionProof {
    /// Insertion-order index of the snippet in the chain (0-indexed).
    pub index:        usize,
    /// rs_merkle proof structure — carries the sibling hashes needed for root reconstruction.
    pub proof:        MerkleProof<Sha3MerkleHasher>,
    /// Merkle root captured at proof generation time.
    pub root:         [u8; 32],
    /// Total number of leaves in the tree when the proof was generated.
    pub total_leaves: usize,
}

// ── AttributionChain ──────────────────────────────────────────────────────────

/// Append-only sovereign provenance chain backed by a SHA-3-256 Merkle tree.
///
/// Every code snippet added via [`append()`] becomes a Merkle leaf.
/// [`root()`] returns the current root over all recorded snippets.
/// [`prove()`] issues a compact inclusion proof for any leaf by index.
/// [`verify()`] checks inclusion by content alone — no index required.
///
/// The id space is content-addressed and identical to [`SemanticVault`] —
/// the same content stored in both subsystems shares one SHA-3-256 key.
///
/// BSM-C Article IX.1: provenance guarantees are cryptographically enforced.
///
/// [`SemanticVault`]: crate::memory::SemanticVault
#[derive(Debug, Default)]
pub struct AttributionChain {
    records: Vec<AttributionRecord>,
    leaves:  Vec<[u8; 32]>,
}

impl AttributionChain {
    /// Create an empty attribution chain.
    pub fn new() -> Self {
        Self { records: Vec::new(), leaves: Vec::new() }
    }

    /// Append a code snippet and record its provenance as a new Merkle leaf.
    ///
    /// Computes `SHA-3-256(content)` as both the leaf hash and the canonical `id`
    /// (hex-encoded). Duplicate content appends a second leaf — the chain is a
    /// log, not a set.
    ///
    /// Returns the 64-char SHA-3-256 hex id of the appended snippet.
    pub fn append(
        &mut self,
        content:     &[u8],
        description: impl Into<String>,
        namespace:   impl Into<String>,
    ) -> Sha3Hash {
        let content_hash = sha3_32(content);
        let id           = hex::encode(content_hash);

        self.records.push(AttributionRecord {
            id:          id.clone(),
            content_hash,
            description: description.into(),
            namespace:   namespace.into(),
        });
        self.leaves.push(content_hash);

        tracing::debug!(
            bsm_code = "eduba.providence.append",
            id       = %id,
            leaf_idx = self.leaves.len() - 1,
            "Attribution leaf appended"
        );

        id
    }

    /// Current SHA-3-256 Merkle root over all appended snippets.
    ///
    /// Returns `None` when the chain is empty.
    pub fn root(&self) -> Option<[u8; 32]> {
        if self.leaves.is_empty() {
            return None;
        }
        MerkleTree::<Sha3MerkleHasher>::from_leaves(&self.leaves).root()
    }

    /// Hex-encoded Merkle root — suitable for logging and display.
    ///
    /// Returns `None` when the chain is empty.
    pub fn root_hex(&self) -> Option<String> {
        self.root().map(hex::encode)
    }

    /// Number of snippets recorded in the chain.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// `true` when the chain holds no entries.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// All attribution records in insertion order.
    pub fn records(&self) -> &[AttributionRecord] {
        &self.records
    }

    /// Look up a single record by its SHA-3-256 hex id.
    pub fn get(&self, id: &str) -> Option<&AttributionRecord> {
        self.records.iter().find(|r| r.id == id)
    }

    /// Generate a Merkle inclusion proof for the snippet at `index`.
    ///
    /// Returns `None` if `index` is out of bounds or the chain is empty.
    pub fn prove(&self, index: usize) -> Option<AttributionProof> {
        if index >= self.leaves.len() {
            return None;
        }
        let tree  = MerkleTree::<Sha3MerkleHasher>::from_leaves(&self.leaves);
        let root  = tree.root()?;
        let proof = tree.proof(&[index]);
        Some(AttributionProof {
            index,
            proof,
            root,
            total_leaves: self.leaves.len(),
        })
    }

    /// Verify that `content` is included in the current Merkle tree.
    ///
    /// Steps:
    /// 1. Hash `content` → `leaf_hash`.
    /// 2. Locate the first insertion index that matches.
    /// 3. Generate and verify the Merkle proof against the current root.
    ///
    /// Returns `false` when the chain is empty, the content was never
    /// appended, or the Merkle proof verification fails.
    pub fn verify(&self, content: &[u8]) -> bool {
        if self.leaves.is_empty() {
            return false;
        }

        let leaf_hash = sha3_32(content);
        let id        = hex::encode(leaf_hash);

        let Some(idx) = self.records.iter().position(|r| r.id == id) else {
            return false;
        };

        let tree = MerkleTree::<Sha3MerkleHasher>::from_leaves(&self.leaves);
        let Some(root) = tree.root() else {
            return false;
        };

        tree.proof(&[idx]).verify(root, &[idx], &[leaf_hash], self.leaves.len())
    }
}

// ── SHA-3-256 helper ──────────────────────────────────────────────────────────

fn sha3_32(data: &[u8]) -> [u8; 32] {
    let mut h = Sha3_256::new();
    h.update(data);
    h.finalize().into()
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use rs_merkle::Hasher;

    #[test]
    fn new_chain_is_empty_and_rootless() {
        let chain = AttributionChain::new();
        assert!(chain.is_empty());
        assert_eq!(chain.len(), 0);
        assert!(chain.root().is_none());
        assert!(chain.root_hex().is_none());
    }

    #[test]
    fn append_returns_64_char_hex_id() {
        let mut chain = AttributionChain::new();
        let id = chain.append(b"fn sovereign() {}", "test fn", "ns");
        assert_eq!(id.len(), 64);
        assert_eq!(chain.len(), 1);
    }

    #[test]
    fn root_present_after_first_append() {
        let mut chain = AttributionChain::new();
        chain.append(b"data", "d", "ns");
        assert!(chain.root().is_some());
    }

    #[test]
    fn root_changes_with_each_append() {
        let mut chain = AttributionChain::new();
        chain.append(b"alpha", "a", "ns");
        let r1 = chain.root().unwrap();
        chain.append(b"beta", "b", "ns");
        let r2 = chain.root().unwrap();
        assert_ne!(r1, r2);
    }

    #[test]
    fn root_hex_is_64_chars() {
        let mut chain = AttributionChain::new();
        chain.append(b"sovereign", "s", "ns");
        assert_eq!(chain.root_hex().unwrap().len(), 64);
    }

    #[test]
    fn verify_included_content() {
        let mut chain = AttributionChain::new();
        let content = b"pub fn encrypt(data: &[u8]) -> Vec<u8> { todo!() }";
        chain.append(content, "AES encrypt", "krypt-db");
        chain.append(b"other snippet", "other", "ns");
        assert!(chain.verify(content));
    }

    #[test]
    fn verify_excluded_content_returns_false() {
        let mut chain = AttributionChain::new();
        chain.append(b"snippet", "s", "ns");
        assert!(!chain.verify(b"not in chain"));
    }

    #[test]
    fn verify_empty_chain_returns_false() {
        assert!(!AttributionChain::new().verify(b"anything"));
    }

    #[test]
    fn prove_generates_valid_proof() {
        let mut chain = AttributionChain::new();
        chain.append(b"alpha", "a", "ns");
        chain.append(b"beta",  "b", "ns");
        chain.append(b"gamma", "g", "ns");

        let p    = chain.prove(1).expect("index 1 must have a proof");
        let leaf = sha3_32(b"beta");
        assert!(p.proof.verify(p.root, &[p.index], &[leaf], p.total_leaves));
    }

    #[test]
    fn prove_out_of_bounds_returns_none() {
        let chain = AttributionChain::new();
        assert!(chain.prove(0).is_none());

        let mut chain = AttributionChain::new();
        chain.append(b"only leaf", "l", "ns");
        assert!(chain.prove(1).is_none());
    }

    #[test]
    fn get_by_id_roundtrip() {
        let mut chain = AttributionChain::new();
        let id = chain.append(b"get_test", "desc", "ns-get");
        let rec = chain.get(&id).expect("record must exist");
        assert_eq!(rec.id, id);
        assert_eq!(rec.namespace, "ns-get");
    }

    #[test]
    fn sha3_hasher_is_deterministic() {
        let h1 = Sha3MerkleHasher::hash(b"AUTARCH");
        let h2 = Sha3MerkleHasher::hash(b"AUTARCH");
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 32);
    }

    #[test]
    fn sha3_hasher_concat_is_order_sensitive() {
        let a = [0u8; 32];
        let mut b = [0u8; 32];
        b[0] = 1;
        let ab = Sha3MerkleHasher::concat_and_hash(&a, Some(&b));
        let ba = Sha3MerkleHasher::concat_and_hash(&b, Some(&a));
        assert_ne!(ab, ba, "Merkle concat must be order-sensitive");
    }

    #[test]
    fn sha3_hasher_concat_none_doubles_left() {
        let a  = [7u8; 32];
        let ab = Sha3MerkleHasher::concat_and_hash(&a, Some(&a));
        let a_none = Sha3MerkleHasher::concat_and_hash(&a, None);
        assert_eq!(ab, a_none, "None right must duplicate left hash");
    }
}
