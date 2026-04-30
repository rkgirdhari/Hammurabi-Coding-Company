# AUTARCH OS — Troubleshooting Guide

## Common Issues

### Build Failures

**`error[E0432]: unresolved import`**

```bash
cargo clean && cargo build --all
```

If the issue persists, check that all workspace members are listed in the root `Cargo.toml`.

---

**`cargo deny check` fails with advisory**

```bash
cargo update <crate-name>
```

If the advisory has no fix yet, add a temporary exception to `deny.toml`:
```toml
[[advisories.ignore]]
id = "RUSTSEC-XXXX-XXXX"
reason = "No fix available — tracking issue: [link]"
```

---

**`crucible validate` fails Gate 9**

Gate 9 (Philosophy) detected a Zero-Trace violation. Find it with:

```bash
grep -rn "localStorage\|indexedDB\|sendBeacon\|firebase" . \
  --include="*.ts" --include="*.tsx" --include="*.js" \
  --exclude-dir=node_modules --exclude-dir=target
```

---

### Secret Store Issues

**`SecretNotFound` in production mode**

Production mode (`AUTARCH_BUILD_TARGET=production`) requires OS keyring:

```bash
# macOS
security add-generic-password -s "autarch-os" -a "VENICE_API_KEY" -w "your-key"

# Linux (secret-tool)
secret-tool store --label="AUTARCH VENICE_API_KEY" service autarch-os username VENICE_API_KEY

# Windows (Credential Manager)
cmdkey /generic:"autarch-os/VENICE_API_KEY" /user:autarch /pass:your-key
```

---

**Dev mode secrets**

Set `AUTARCH_BUILD_TARGET=dev` and use `.env`:

```bash
export AUTARCH_BUILD_TARGET=dev
cp .env.example .env  # Fill in real values
```

---

### TPM Issues

**`TpmError::StubMode` in logs**

Expected behavior — TPM is stubbed until real hardware is available. This is not an error in development.

For production, enable real TPM:
1. Verify `/dev/tpm0` exists: `ls /dev/tpm*`
2. Enable `tss-esapi` feature in `krypt-db/Cargo.toml`
3. Set `TCTI` env var: `export TCTI="device:/dev/tpm0"`
4. Run `cargo test --package krypt-db --features hardware-keys`

---

### eBPF Issues

**`No CAP_BPF — activating userspace monitor`**

Expected on non-root systems. Userspace fallback is active (Article VII.3).

For real eBPF monitoring:
```bash
# Grant CAP_BPF to the binary
sudo setcap cap_bpf+ep ./target/release/monitor

# Or run as root (development only)
sudo cargo run --bin monitor -- start
```

---

### GUI Issues

**`autarch-ide-gui` fails to start**

```powershell
cargo run -p origami-fe --bin autarch-ide-gui
```

---

**The GUI crate path still says `src-tauri`**

Expected for now. `origami-fe\src-tauri` is a retained path name from the older frontend layout, but the active runtime is pure Rust `egui`/`eframe`.

If the GUI fails to compile, rebuild the crate directly:

```powershell
cargo build -p origami-fe
```
