// BSM-C Namespace Validator — BSM-C Living Registry v6.13
//
// Every intent must declare a namespace before reaching the Crucible.
// Namespaces map to the 600+ BSM-CODEs in the Eduba Vault taxonomy.
//
// Zero-Trace: lookup is RAM-only, no persistence.

use std::collections::HashMap;

/// Metadata attached to every registered BSM-C namespace.
#[derive(Debug, Clone)]
pub struct NamespaceMeta {
    /// Semver string (e.g. "6.13.0", "4.0.0").
    pub version: String,
    /// True if this namespace enforces Zero-Trace (Article II).
    pub zero_trace: bool,
    /// BSM-C Living Registry description.
    pub description: String,
}

/// BSM-C namespace registry — 600+ BSM-CODEs across all Hammurabi SCOS domains.
pub struct NamespaceValidator {
    namespaces: HashMap<String, NamespaceMeta>,
}

impl NamespaceValidator {
    /// Build the validator pre-loaded with all BSM-C Living Registry namespaces.
    pub fn with_defaults() -> Self {
        let mut ns: HashMap<String, NamespaceMeta> = HashMap::new();

        // (name, version, zero_trace, description)
        let entries: &[(&str, &str, bool, &str)] = &[
            // ── AUTARCH OS Core ────────────────────────────────────────────
            ("autarch",          "4.0.0", true,  "AUTARCH OS core sovereign layer"),
            ("autarch-ide",      "4.0.0", true,  "AUTARCH IDE L0→L4 orchestrator"),
            ("kernel",           "4.0.0", true,  "Hammurabi SCOS kernel — signed-binary executor"),
            ("bootloader",       "4.0.0", true,  "Genesis Boot entry-point"),
            ("ziggurat",         "4.0.0", true,  "AUTARCH Ziggurat sovereign architecture"),
            ("blossom",          "6.13.0", true, "Blossom Build v6.13 — active release"),

            // ── BSM-C Compiler ─────────────────────────────────────────────
            ("bsm-c",            "6.13.0", true, "BSM-C Sovereign Compiler"),
            ("compile",          "6.13.0", true, "Compilation pipeline (L0→L4)"),
            ("lexer",            "6.13.0", true, "BSM-C lexer"),
            ("parser",           "6.13.0", true, "BSM-C parser"),
            ("ast",              "6.13.0", true, "Abstract Syntax Tree"),
            ("semantic",         "6.13.0", true, "Semantic analysis"),
            ("codegen",          "6.13.0", true, "Code generation (Rust / TypeScript)"),
            ("crystal",          "6.13.0", true, "Crystal Engine — L1 schema → L2 BSM markers"),
            ("snowflake",        "6.13.0", true, "Unique provenance ID / Snowflake Injection"),
            ("sovereignty-points","6.13.0",true, "21 BSM-C 6.13 SovereigntyPoints enforcement"),

            // ── Deterministic Forge ────────────────────────────────────────
            ("deterministic-forge","6.13.0",true,"Hermetic clean-room build (eTEE)"),
            ("polymorphic",      "6.13.0", true, "Polymorphic Engine — runtime binary mutation"),
            ("hourglass",        "6.13.0", true, "Hourglass Protocol — Sand Code half-life"),

            // ── Nine Gates / Crucible ──────────────────────────────────────
            ("nine-gates",       "6.13.0", true, "Nine Gates of Sovereignty gauntlet"),
            ("crucible",         "6.13.0", true, "Nine Gates CLI validator / Crucible"),
            ("terminus",         "6.13.0", true, "TERMINUS Executioner — final bit-level audit"),
            ("sovereign-refusal","6.13.0", true, "Refusal as a Right — Crucible refuse() trigger"),

            // ── Identity & Constitution ────────────────────────────────────
            ("ramg",             "4.0.0", true,  "RAMG-CORE identity layer"),
            ("ramg-core",        "4.0.0", true,  "RamG Core 4.0 — neurological identity hash"),
            ("constitution",     "4.0.0", true,  "Nine Canonicles of the Hammurabi Constitution"),
            ("nine-canonicles",  "4.0.0", true,  "Nine Canonicles — constitutional law"),
            ("sovereignty",      "4.0.0", true,  "Sovereignty enforcement layer"),
            ("identity-hash",    "4.0.0", true,  "SHA-3-256 / SHA-256 identity hash registry (NIST FIPS 202)"),

            // ── Zero-Trace Protocol ────────────────────────────────────────
            ("zero-trace",       "4.0.0", true,  "Zero-Trace Protocol — no persistent artifacts"),
            ("hyper-purge",      "4.0.0", true,  "Hyper-Purge — TERMINUS-triggered RAM wipe"),
            ("monitor",          "4.0.0", true,  "Zero-Trace enforcement monitor"),
            ("ztp",              "4.0.0", true,  "ZTP Scan — Digital Breadcrumb detector"),

            // ── Orchestration ──────────────────────────────────────────────
            ("konjure",          "4.0.0", true,  "Konjure Orchestrator — AI request router"),
            ("ramgenie",         "4.0.0", true,  "RAMGenie intent parser + RAMemory"),
            ("intent",           "4.0.0", true,  "Intent processing (L0 Wish → L1 Structure)"),
            ("memory",           "4.0.0", true,  "RAM-resident code pattern recall"),
            ("ramemory",         "4.0.0", true,  "RAMemory — RAM-only session memory store"),
            ("context-hydration","4.0.0", true,  "Context Hydration — Knowledge Graph warm-start"),
            ("knowledge-graph",  "4.0.0", true,  "Knowledge Graph — relationship map of all assets"),

            // ── Vanguard Agents ────────────────────────────────────────────
            ("vanguard",         "4.0.0", true,  "Thirty Vanguard — AI agent swarm"),
            ("chare",            "4.0.0", true,  "Chare — Evolutionary Stability Audit (Gate 8)"),
            ("tailor",           "4.0.0", true,  "Tailoring-Thread — bespoke developer adapter"),
            ("scribe",           "4.0.0", true,  "Scribe Vanguard — documentation + Providence"),
            ("genesis-agent",    "4.0.0", true,  "Genesis Vanguard — ML-DSA-65 + Merkle artifact signing (NIST FIPS 204)"),

            // ── Forge & Workspace ──────────────────────────────────────────
            ("forge",            "4.0.0", true,  "Forge — L2→L3 workspace compiler"),
            ("genesis",          "4.0.0", true,  "Genesis Commons — ML-DSA-65 + Merkle signing (NIST FIPS 204)"),
            ("genesis-commons",  "4.0.0", true,  "Genesis Commons marketplace for Sovereign assets"),

            // ── Eduba Vault / Storage Ring ─────────────────────────────────
            ("eduba",            "4.0.0", true,  "Eduba Vault — Sovereign asset library"),
            ("storage",          "4.0.0", true,  "Storage abstraction"),
            ("krypt-db",         "4.0.0", true,  "Krypt.DB — AES-256-GCM + Honey Encryption store"),
            ("krypt",            "4.0.0", true,  "Krypt primitives — AES-256-GCM / Argon2id"),
            ("encryption",       "4.0.0", true,  "Encryption primitives"),
            ("honey-encryption", "4.0.0", true,  "Honey Encryption — decoy-plaintext defense"),
            ("soul-shard",       "4.0.0", true,  "Shard Safe Harbor — SDBP storage sharding"),
            ("storage-ring",     "4.0.0", true,  "Sovereign Storage Ring — distributed vault"),
            ("signature-ring",   "4.0.0", true,  "Signature Ring — multi-sig key ceremony"),

            // ── CRDT / Sync ────────────────────────────────────────────────
            ("crdt",             "4.0.0", true,  "Fractal CRDT — conflict-free replicated types"),
            ("fractal-crdt",     "4.0.0", true,  "Fractal CRDTs — intent-level sync (not just text)"),
            ("fold",             "4.0.0", true,  "Fold Stack — Foldable trait (Collapsed/Latent/Unfolded)"),
            ("sync",             "4.0.0", true,  "Zero-Latency Sink sync engine"),

            // ── Forensics & Audit ──────────────────────────────────────────
            ("forensics",        "6.13.0", true, "Forensic Audit Protocol — tamper-evident Black Box"),
            ("sha3",             "7.0.0",  true, "SHA-3-256 Source Attribution Ledger (NIST FIPS 202)"),
            ("sha3-attestation", "7.0.0",  true, "SHA-3-256 Merkle-tree vault attestation (NIST FIPS 202)"),
            ("providence",       "7.0.0",  true, "Providence Engine — code lineage / birth certificate"),
            ("audit-ledger",     "7.0.0",  true, "Append-only SHA-3-256 audit log (NIST FIPS 202)"),
            ("license-gate",     "6.13.0", true, "License Gate — Sovereign-Compatible license scanner"),
            ("pattern-store",    "6.13.0", true, "Pattern Storage — abstract logic template vault"),

            // ── Tree-sitter / AST Surgery ──────────────────────────────────
            ("treesitter",       "6.13.0", true, "Tree-sitter — AST surgical layer"),
            ("ast-graph",        "6.13.0", true, "Early AST Graph Memory — JIT hook store"),
            ("ast-surgical",     "6.13.0", true, "AST Surgical Verify — semantic consistency check"),

            // ── Cross-Modal Translation ────────────────────────────────────
            ("cmtl",             "6.13.0", true, "Cross-Modal Translation Layer — Universal Translator"),
            ("semantic-bridge",  "6.13.0", true, "CMTL Semantic Bridge — human↔machine logic link"),
            ("token-tensor",     "6.13.0", true, "Token-to-Tensor Mapping — LLM token → BSM-C Point"),
            ("modal-identity",   "6.13.0", true, "Modal Identity Check — cross-modal output audit"),

            // ── Recursive Genetic Protocol (Digital Factory) ───────────────
            ("rgp",              "6.13.0", true, "Recursive Genetic Protocol — child model synthesis"),
            ("digital-factory",  "6.13.0", true, "Digital Factory — self-replicating model pipeline"),
            ("soul-garden",      "4.0.0", true,  "Soul Garden — child model training simulation"),
            ("inheritance",      "6.13.0", true, "Trait Inheritance — SHA-3-256-verified lineage chain (NIST FIPS 202)"),
            ("recursive-audit",  "6.13.0", true, "Recursive Audit Lock — parent/child ledger verify"),

            // ── Edge & Resilience ──────────────────────────────────────────
            ("edge",             "6.13.0", true, "Edge Functions — WASM local-first relay"),
            ("wasm-edge",        "6.13.0", true, "WASM Edge module — disconnected mode executor"),
            ("wasi",             "6.13.0", true, "WASI-Healer — Miri-powered unsafe boundary auditor"),
            ("progressive",      "4.0.0", true,  "Progressive Enhancement Protocol"),

            // ── Physics-Based UI ───────────────────────────────────────────
            ("physics-ui",       "6.13.0", true, "Physics-UI Link — configuration as physics"),
            ("origami-fe",       "4.0.0", false, "Origami-FE — WASM/GUI Folding Sovereign Frontend"),
            ("origami",          "4.0.0", false, "Origami surface — Rismatic folding UI layer"),
            ("rismatic",         "4.0.0", false, "Rismatic Ocular — 3D knowledge-graph UI mode"),
            ("ui",               "4.0.0", false, "UI components"),
            ("commands",         "4.0.0", false, "Tauri commands"),
            ("plugins",          "4.0.0", false, "Plugin system"),
            ("state",            "4.0.0", true,  "Application state (Substrate State)"),

            // ── Accordion-BE / Axum Backend ────────────────────────────────
            ("accordion-be",     "4.0.0", true,  "Accordion-BE — folding Axum REST backend"),
            ("accordion",        "4.0.0", true,  "Accordion fold — backend lazy-unfold on demand"),
            ("api",              "4.0.0", true,  "API contracts"),
            ("handlers",         "4.0.0", true,  "Request handlers"),
            ("middleware",       "4.0.0", true,  "Middleware"),
            ("routes",           "4.0.0", true,  "Route definitions"),
            ("db",               "4.0.0", true,  "Database layer"),

            // ── Highway / Inference Bus ────────────────────────────────────
            ("highway",          "4.0.0", true,  "Highway — Inference Bus / A2A relay"),
            ("inference-bus",    "4.0.0", true,  "Inference Bus — low-latency agent request relay"),
            ("muscelii",         "4.0.0", true,  "Muscelii Network — P2P sovereign mesh"),
            ("scp",              "4.0.0", true,  "Sovereign Communication Protocol — P2P tunnel"),
            ("relay",            "4.0.0", true,  "Relay — edge synchronisation node"),

            // ── SDBP / Economy ─────────────────────────────────────────────
            ("sdbp",             "4.0.0", true,  "Sovereign Data Bridge Protocol ($VVV)"),
            ("vvv",              "4.0.0", true,  "SDBP $VVV token — Sovereign Value Vehicle"),
            ("blind-rfp",        "4.0.0", true,  "Blind RFP — anonymous sovereign procurement"),
            ("settlement",       "4.0.0", true,  "SDBP 90/10 settlement engine"),
            ("hourglass-sand",   "6.13.0", true, "Sand Code execution grain erosion tracker"),

            // ── ADHDAI / Burst Engine ──────────────────────────────────────
            ("adhdai",           "4.0.0", true,  "ADHDAI — Burst Engine (ADHD-AI cognitive layer)"),
            ("burst",            "4.0.0", true,  "ADHDAI burst mode — hyperfocus sprint"),
            ("focus",            "4.0.0", true,  "ADHDAI focus mode — single-thread execution"),

            // ── Venice AI Integration ──────────────────────────────────────
            ("venice",           "4.0.0", true,  "Venice AI — sovereign LLM integration"),

            // ── Auth / Session ─────────────────────────────────────────────
            ("auth",             "4.0.0", true,  "Authentication (server-side only)"),
            ("session",          "4.0.0", true,  "Session management — RAM-only"),
            ("jwt",              "4.0.0", true,  "JWT — server-side only, never localStorage"),

            // ── Temporal / Replay ──────────────────────────────────────────
            ("temporal-replay",  "4.0.0", true,  "Temporal Replay Engine — BSM crease history"),
            ("context-crease",   "4.0.0", true,  "Context Crease — SHA-3-256-stamped fold marker (NIST FIPS 202)"),

            // ── Infrastructure / Config ────────────────────────────────────
            ("config",           "4.0.0", true,  "Configuration (physics-based constraints)"),
            ("cache",            "4.0.0", true,  "Cache layer — RAM-only"),
            ("queue",            "4.0.0", true,  "Task queue"),
            ("events",           "4.0.0", true,  "Event system"),

            // ── Common Types ───────────────────────────────────────────────
            ("default",          "1.0.0", true,  "Default namespace fallback"),
            ("error",            "1.0.0", true,  "Error types"),
            ("types",            "1.0.0", true,  "Common types"),
            ("models",           "1.0.0", true,  "Data models"),
            ("validate",         "1.0.0", true,  "Validation pipeline"),
        ];

        for (name, ver, zt, desc) in entries {
            ns.insert(
                name.to_string(),
                NamespaceMeta {
                    version: ver.to_string(),
                    zero_trace: *zt,
                    description: desc.to_string(),
                },
            );
        }

        Self { namespaces: ns }
    }

    pub fn is_valid(&self, namespace: &str) -> bool {
        self.namespaces.contains_key(namespace)
    }

    pub fn get(&self, namespace: &str) -> Option<&NamespaceMeta> {
        self.namespaces.get(namespace)
    }

    pub fn count(&self) -> usize {
        self.namespaces.len()
    }
}
