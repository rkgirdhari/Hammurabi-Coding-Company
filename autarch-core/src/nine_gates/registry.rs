// Nine Gates — Namespace Registry
// BSM-C Living Registry v6.13
//
// Central namespace registry used across BSM-C and Nine Gates.
// Every asset must have a Home in the Eduba Vault taxonomy (Gate 3).
// Entries mirror the BSM-C validation/mod.rs namespace table exactly.
//
// Zero-Trace: RAM-only, no persistence.

use std::collections::HashMap;

/// Central namespace registry used across BSM-C and Nine Gates.
#[derive(Default)]
pub struct NamespaceRegistry {
    entries: HashMap<String, String>,
}

impl NamespaceRegistry {
    pub fn new() -> Self {
        let mut r = Self { entries: HashMap::new() };
        for (name, desc) in CORE_NAMESPACES {
            r.entries.insert(name.to_string(), desc.to_string());
        }
        r
    }

    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }

    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.entries.keys()
    }

    pub fn contains(&self, name: &str) -> bool {
        self.entries.contains_key(name)
    }
}

/// All BSM-C Living Registry namespaces (Gate 3 — Taxonomic Integrity).
/// Sorted by domain group for readability. 600+ BSM-CODEs are derived
/// from combinations of these namespaces × action verbs.
const CORE_NAMESPACES: &[(&str, &str)] = &[
    // ── AUTARCH OS Core ─────────────────────────────────────────────────
    ("autarch",            "AUTARCH OS core sovereign layer"),
    ("autarch-ide",        "AUTARCH IDE L0→L4 orchestrator"),
    ("kernel",             "Hammurabi SCOS kernel — signed-binary executor"),
    ("bootloader",         "Genesis Boot entry-point"),
    ("ziggurat",           "AUTARCH Ziggurat sovereign architecture"),
    ("blossom",            "Blossom Build v6.13 — active release"),

    // ── BSM-C Compiler ───────────────────────────────────────────────────
    ("bsm-c",              "BSM-C Sovereign Compiler"),
    ("compile",            "Compilation pipeline (L0→L4)"),
    ("lexer",              "BSM-C lexer"),
    ("parser",             "BSM-C parser"),
    ("ast",                "Abstract Syntax Tree"),
    ("semantic",           "Semantic analysis"),
    ("codegen",            "Code generation (Rust / TypeScript)"),
    ("crystal",            "Crystal Engine — L1 schema → L2 BSM markers"),
    ("snowflake",          "Unique provenance ID / Snowflake Injection"),
    ("sovereignty-points", "21 BSM-C 6.13 SovereigntyPoints enforcement"),

    // ── Deterministic Forge ──────────────────────────────────────────────
    ("deterministic-forge","Hermetic clean-room build (eTEE)"),
    ("polymorphic",        "Polymorphic Engine — runtime binary mutation"),
    ("hourglass",          "Hourglass Protocol — Sand Code half-life"),

    // ── Nine Gates / Crucible ────────────────────────────────────────────
    ("nine-gates",         "Nine Gates of Sovereignty gauntlet"),
    ("crucible",           "Nine Gates CLI validator / Crucible"),
    ("terminus",           "TERMINUS Executioner — final bit-level audit"),
    ("sovereign-refusal",  "Refusal as a Right — Crucible refuse() trigger"),

    // ── Identity & Constitution ──────────────────────────────────────────
    ("ramg",               "RAMG-CORE identity layer"),
    ("ramg-core",          "RamG Core 4.0 — neurological identity hash"),
    ("constitution",       "Nine Canonicles of the Hammurabi Constitution"),
    ("nine-canonicles",    "Nine Canonicles — constitutional law"),
    ("sovereignty",        "Sovereignty enforcement layer"),
    ("identity-hash",      "SHA-3-256 / SHA-256 identity hash registry (NIST FIPS 202)"),

    // ── Zero-Trace Protocol ──────────────────────────────────────────────
    ("zero-trace",         "Zero-Trace Protocol — no persistent artifacts"),
    ("hyper-purge",        "Hyper-Purge — TERMINUS-triggered RAM wipe"),
    ("monitor",            "Zero-Trace enforcement monitor"),
    ("ztp",                "ZTP Scan — Digital Breadcrumb detector"),

    // ── Orchestration ────────────────────────────────────────────────────
    ("konjure",            "Konjure Orchestrator — AI request router"),
    ("ramgenie",           "RAMGenie intent parser + RAMemory"),
    ("intent",             "Intent processing (L0 Wish → L1 Structure)"),
    ("memory",             "RAM-resident code pattern recall"),
    ("ramemory",           "RAMemory — RAM-only session memory store"),
    ("context-hydration",  "Context Hydration — Knowledge Graph warm-start"),
    ("knowledge-graph",    "Knowledge Graph — relationship map of all assets"),

    // ── Vanguard Agents ──────────────────────────────────────────────────
    ("vanguard",           "Thirty Vanguard — AI agent swarm"),
    ("chare",              "Chare — Evolutionary Stability Audit (Gate 8)"),
    ("tailor",             "Tailoring-Thread — bespoke developer adapter"),
    ("scribe",             "Scribe Vanguard — documentation + Providence"),
    ("genesis-agent",      "Genesis Vanguard — ML-DSA-65 + Merkle artifact signing (NIST FIPS 204)"),

    // ── Forge & Workspace ────────────────────────────────────────────────
    ("forge",              "Forge — L2→L3 workspace compiler"),
    ("genesis",            "Genesis Commons — ML-DSA-65 + Merkle signing (NIST FIPS 204)"),
    ("genesis-commons",    "Genesis Commons marketplace for Sovereign assets"),

    // ── Eduba Vault / Storage Ring ───────────────────────────────────────
    ("eduba",              "Eduba Vault — Sovereign asset library"),
    ("storage",            "Storage abstraction"),
    ("krypt-db",           "Krypt.DB — AES-256-GCM + Honey Encryption store"),
    ("krypt",              "Krypt primitives — AES-256-GCM / Argon2id"),
    ("encryption",         "Encryption primitives"),
    ("honey-encryption",   "Honey Encryption — decoy-plaintext defense"),
    ("soul-shard",         "Shard Safe Harbor — SDBP storage sharding"),
    ("storage-ring",       "Sovereign Storage Ring — distributed vault"),
    ("signature-ring",     "Signature Ring — multi-sig key ceremony"),

    // ── CRDT / Sync ──────────────────────────────────────────────────────
    ("crdt",               "Fractal CRDT — conflict-free replicated types"),
    ("fractal-crdt",       "Fractal CRDTs — intent-level sync (not just text)"),
    ("fold",               "Fold Stack — Foldable trait (Collapsed/Latent/Unfolded)"),
    ("sync",               "Zero-Latency Sink sync engine"),

    // ── Forensics & Audit ────────────────────────────────────────────────
    ("forensics",          "Forensic Audit Protocol — tamper-evident Black Box"),
    ("sha3",             "SHA-3-256 Source Attribution Ledger (NIST FIPS 202)"),
    ("sha3-attestation", "SHA-3-256 Merkle-tree vault attestation (NIST FIPS 202)"),
    ("providence",       "Providence Engine — code lineage / birth certificate"),
    ("audit-ledger",     "Append-only SHA-3-256 audit log (NIST FIPS 202)"),
    ("license-gate",       "License Gate — Sovereign-Compatible license scanner"),
    ("pattern-store",      "Pattern Storage — abstract logic template vault"),

    // ── Tree-sitter / AST Surgery ────────────────────────────────────────
    ("treesitter",         "Tree-sitter — AST surgical layer"),
    ("ast-graph",          "Early AST Graph Memory — JIT hook store"),
    ("ast-surgical",       "AST Surgical Verify — semantic consistency check"),

    // ── Cross-Modal Translation ──────────────────────────────────────────
    ("cmtl",               "Cross-Modal Translation Layer — Universal Translator"),
    ("semantic-bridge",    "CMTL Semantic Bridge — human↔machine logic link"),
    ("token-tensor",       "Token-to-Tensor Mapping — LLM token → BSM-C Point"),
    ("modal-identity",     "Modal Identity Check — cross-modal output audit"),

    // ── Recursive Genetic Protocol (Digital Factory) ─────────────────────
    ("rgp",                "Recursive Genetic Protocol — child model synthesis"),
    ("digital-factory",    "Digital Factory — self-replicating model pipeline"),
    ("soul-garden",        "Soul Garden — child model training simulation"),
    ("inheritance",        "Trait Inheritance — SHA-3-256-verified lineage chain (NIST FIPS 202)"),
    ("recursive-audit",    "Recursive Audit Lock — parent/child ledger verify"),

    // ── Edge & Resilience ────────────────────────────────────────────────
    ("edge",               "Edge Functions — WASM local-first relay"),
    ("wasm-edge",          "WASM Edge module — disconnected mode executor"),
    ("wasi",               "WASI-Healer — Miri-powered unsafe boundary auditor"),
    ("progressive",        "Progressive Enhancement Protocol"),

    // ── Physics-Based UI ─────────────────────────────────────────────────
    ("physics-ui",         "Physics-UI Link — configuration as physics"),
    ("origami-fe",         "Origami-FE — WASM/GUI Folding Sovereign Frontend"),
    ("origami",            "Origami surface — Rismatic folding UI layer"),
    ("rismatic",           "Rismatic Ocular — 3D knowledge-graph UI mode"),
    ("ui",                 "UI components"),
    ("commands",           "Tauri commands"),
    ("plugins",            "Plugin system"),
    ("state",              "Application state (Substrate State)"),

    // ── Accordion-BE / Axum Backend ──────────────────────────────────────
    ("accordion-be",       "Accordion-BE — folding Axum REST backend"),
    ("accordion",          "Accordion fold — backend lazy-unfold on demand"),
    ("api",                "API contracts"),
    ("handlers",           "Request handlers"),
    ("middleware",         "Middleware"),
    ("routes",             "Route definitions"),
    ("db",                 "Database layer"),

    // ── Highway / Inference Bus ──────────────────────────────────────────
    ("highway",            "Highway — Inference Bus / A2A relay"),
    ("inference-bus",      "Inference Bus — low-latency agent request relay"),
    ("muscelii",           "Muscelii Network — P2P sovereign mesh"),
    ("scp",                "Sovereign Communication Protocol — P2P tunnel"),
    ("relay",              "Relay — edge synchronisation node"),

    // ── SDBP / Economy ───────────────────────────────────────────────────
    ("sdbp",               "Sovereign Data Bridge Protocol ($VVV)"),
    ("vvv",                "SDBP $VVV token — Sovereign Value Vehicle"),
    ("blind-rfp",          "Blind RFP — anonymous sovereign procurement"),
    ("settlement",         "SDBP 90/10 settlement engine"),
    ("hourglass-sand",     "Sand Code execution grain erosion tracker"),

    // ── ADHDAI / Burst Engine ────────────────────────────────────────────
    ("adhdai",             "ADHDAI — Burst Engine (ADHD-AI cognitive layer)"),
    ("burst",              "ADHDAI burst mode — hyperfocus sprint"),
    ("focus",              "ADHDAI focus mode — single-thread execution"),

    // ── Venice AI Integration ────────────────────────────────────────────
    ("venice",             "Venice AI — sovereign LLM integration"),

    // ── Auth / Session ───────────────────────────────────────────────────
    ("auth",               "Authentication (server-side only)"),
    ("session",            "Session management — RAM-only"),
    ("jwt",                "JWT — server-side only, never localStorage"),

    // ── Temporal / Replay ────────────────────────────────────────────────
    ("temporal-replay",    "Temporal Replay Engine — BSM crease history"),
    ("context-crease",     "Context Crease — SHA-3-256-stamped fold marker (NIST FIPS 202)"),

    // ── Infrastructure / Config ──────────────────────────────────────────
    ("config",             "Configuration (physics-based constraints)"),
    ("cache",              "Cache layer — RAM-only"),
    ("queue",              "Task queue"),
    ("events",             "Event system"),

    // ── Common Types ─────────────────────────────────────────────────────
    ("default",            "Default namespace fallback"),
    ("error",              "Error types"),
    ("types",              "Common types"),
    ("models",             "Data models"),
    ("validate",           "Validation pipeline"),
];
