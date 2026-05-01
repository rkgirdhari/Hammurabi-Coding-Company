# AUTARCH Sovereign

A local-first creation station: turn intent into structured software, with rules and storage you can see.

AUTARCH is a Rust workspace that brings together:

- a **CLI / IDE** for moving an idea from a sentence to a working application
- a **validation pipeline** that checks generated work against declared rules before it is written to disk
- a **local encrypted store** for anything that should be persisted
- **optional bridges** to outside language models, behind explicit gates rather than as the default

The goal is a tool you can read and reason about — not a magic box, and not a permanent platform relationship.

> **About this packet:** The packet under [`docs/venice/`](docs/venice/) is the current **trust and assurance packet**. It explains what can be proven from the repository, what has been validated internally, what is designed for regulated use, what still requires outside review, and how the public domain split is intended to work.

---

## What you can do today

| Surface | Crate | What it is |
| --- | --- | --- |
| Command-line creation station | `autarch-ide` | Type an intent, walk it through the build pipeline, inspect each stage |
| Native + WASM IDE shell | `origami-fe` | The same pipeline behind a `egui`/`eframe` interface |
| Pipeline validator | `crucible` | Runs the project's declared rules against a generated workspace |
| Artifact signer | `genesis` | Produces a signed, hash-anchored record of what was built |
| Backend service | `accordion-be` | An Axum service for the same flow when a server is appropriate |
| Sovereign shell | `s-shell` | A REPL for working with the runtime under stricter session rules |

---

## Getting started

### Prerequisites

- Rust stable (≥ 1.75)
- Cargo
- Git

### Build the CLI

```powershell
cargo build -p autarch-ide
```

### Build a release artifact

```powershell
cargo build --release -p autarch-ide
```

Local artifact paths:

- **Windows:** `target\release\autarch-ide.exe`
- **Linux/macOS:** `target/release/autarch-ide`

### Show the help text

```powershell
cargo run -p autarch-ide -- --help
```

### One working example

Print the pipeline map in development mode:

```powershell
cargo run -p autarch-ide -- --passphrase "phase1-demo" --dev pipeline
```

That command exercises the local boot path and prints the active pipeline stages.

---

## The pipeline, in plain language

AUTARCH moves a request through five named stages. Each stage produces something the next stage can read.

| Stage | What it does |
| --- | --- |
| **L0 — intent** | Capture what the user is asking for as plain text |
| **L1 — schema** | Turn that text into a structured description of entities, fields, and features |
| **L2 — workspace** | Expand the schema into a project layout the system can build |
| **L3 — validation** | Run the project's declared rules over the workspace before it is trusted |
| **L4 — artifact** | Produce a signed, hash-anchored record of what was built |

You can stop at any stage. Each stage is meant to be inspectable — not a black box.

---

## Optional model connectivity

AUTARCH can call an external language model to assist with intent parsing. This is **off by default**.

- Without an API key, the L0→L1 step uses a deterministic local parser
- With a key, the system can call models such as `llama-3.3-70b` and `qwen-2.5-coder-32b` for richer parsing
- All outbound calls pass through an opt-in bridge gate; the request can be inspected before it fires
- Responses are not stored in plaintext

The point is to make outside connectivity a deliberate choice, not an invisible default.

---

## How storage works

When AUTARCH persists data, it does so through `krypt-db`, an encrypted local store. Session state is held in memory and cleared when the process exits, unless the user explicitly seals it. There is no telemetry pipeline.

---

## What is not yet finished (honest)

- The `origami-fe` crate path still uses a legacy `src-tauri` directory name even though the runtime is now `egui`/`eframe`
- Some product surfaces are mid-migration from older Tauri/React-era documentation
- Hardware-backed flows (TPM, YubiKey, TEE) are presently software-bridged — physical-device integrations remain a later milestone
- External AI bridges depend on optional configuration and are not required for the offline CLI path
- An external security audit has not yet been engaged

These are tracked openly rather than buried in a roadmap.

---

## Documentation

| File | Purpose |
| --- | --- |
| [`docs/venice/`](docs/venice/) | Trust and assurance packet — first-read overview |
| [`docs/marketing_launch.md`](docs/marketing_launch.md) | Public sites and domain content map |
| [`docs/validation_templates.md`](docs/validation_templates.md) | Reusable evidence, audit, legal, and project templates |
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | Current state, phases, and carry-forward debt |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | System architecture overview |
| [`docs/deployment_config.md`](docs/deployment_config.md) | Build, deployment, and verification instructions |
| [`docs/KB/faq.md`](docs/KB/faq.md) | Operator FAQ |
| [`docs/KB/troubleshooting.md`](docs/KB/troubleshooting.md) | Common failure modes and remedies |
| [`CONSTITUTION.md`](CONSTITUTION.md) | The project's declared rules, in code-readable form |
| [`GOVERNANCE.md`](GOVERNANCE.md) | Roles, release process, and how rules change |

---

## Planned public domain split

The repository is being positioned around a three-domain public structure.

| Domain | Planned role |
| --- | --- |
| **`hammurabi.click`** | Product and customer site for AUTARCH and future Hammurabi-made software — product pages, pricing, licensing, support, release notes, and customer updates |
| **`hammurabicodingcompany.com`** | Corporate authority site — company mission, executive identity, investor materials, governance, and business credibility |
| **`code.creator`** | Developer-facing AUTARCH surface — technical docs, integration guidance, and future builder-facing tooling |

This is a **planned public routing model**, not a claim that all three sites are already deployed from this repository today.

---

## Who this is for

AUTARCH is built to be useful across more than one audience:

- **Developers** who want a creation station they can read end to end
- **Learners** who want to see how intent becomes structure becomes application
- **Small teams and community groups** that need understandable, adaptable infrastructure
- **Privacy-conscious builders** who want local control and explicit rules

If you never write Rust, the [trust and assurance packet](docs/venice/) is meant to be readable on its own.

---

## License

See [`LICENSE`](LICENSE).
