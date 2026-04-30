# AUTARCH OS — FAQ

**Q: Why Rust instead of Go or Python?**

Rust provides memory safety without garbage collection, making it ideal for:
- Crypto primitives (no GC pauses during key operations)
- eBPF programs (must compile to valid BPF bytecode)
- Zero-cost abstractions for the sovereignty enforcement layer
- `zeroize` crate for cryptographic secret erasure

---

**Q: Why use egui/eframe instead of Electron or Tauri?**

AUTARCH's active GUI is a pure Rust `egui`/`eframe` application:
- No Chromium bundle
- No embedded webview runtime
- Shared Rust types across CLI and GUI surfaces
- Native binary and WASM targets from the same crate

The GUI crate still lives under `origami-fe\src-tauri` as a retained legacy path name. That path does **not** mean Tauri is still part of the runtime.

---

**Q: Is Venice AI Zero-Trace compliant?**

Venice AI is used **server-side only** via `autarch-core/src/venice/`. The API key
is stored in the OS keyring (Article V). No user behavioral data is sent to Venice —
only code synthesis prompts from the whitelist in `venice/sandbox.rs`.

Venice AI's privacy policy allows server-side API usage without user data sharing.

---

**Q: Can I use a different AI provider instead of Venice AI?**

Yes. Replace the `VeniceClient` in `autarch-core/src/venice/mod.rs` with any
OpenAI-compatible API client. The `LlmSandbox` in `venice/sandbox.rs` is
provider-agnostic — it wraps any `chat_raw()` implementation.

---

**Q: What's the difference between TPM stub mode and production mode?**

- **Stub mode** (default): `seal()`/`unseal()` return `TpmError::StubMode`. Keys
  are derived from Argon2id password only (no hardware binding).
- **Production mode**: Enable `tss-esapi` feature + real TPM 2.0 hardware.
  Keys are sealed to the TPM PCR state — unreadable without the originating device.

---

**Q: Why is the Nine Gates validator a separate crate (`crucible`) and not built into CI only?**

The Nine Gates is a **development-time** tool that developers run locally before committing.
Making it a standalone binary means:
- Runs in < 1 second for incremental checks
- IDE integration via VSCode tasks
- Can be called from pre-commit hooks (future work)
- CI uses the same binary — no discrepancy between local and CI validation

---

**Q: How do I report a security vulnerability?**

See `SECURITY.md`. In short: email <hcc@hammurabicodingcompany.com> directly. PGP is permanently prohibited (Article IX.3) — plain email is correct. Do not open a public GitHub issue.
