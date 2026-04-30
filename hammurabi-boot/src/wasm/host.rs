// hammurabi-boot — WASM Host Function Table
//
// These are the ONLY syscalls the sovereign kernel is permitted to make.
// No POSIX. No Win32 import table. Each function is a capability boundary.
//
// Phase γ: all implementations are stubs that log and return success.
// Phase δ: real implementations wired to vanguard::CapabilityStore,
//           krypt-db::SovereignIdentity, genesis::MerkleLog, and the framebuffer.
//
// Host function signature:  fn(&mut Instance, args: Vec<Val>) -> Result<Vec<Val>, HammurError>

use alloc::vec::Vec;
use crate::HammurError;
use super::runtime::Instance;
use super::decode::Val;

// ── Host entry ───────────────────────────────────────────────────────────────

pub type HostFn = fn(&mut Instance, Vec<Val>) -> Result<Vec<Val>, HammurError>;

pub struct HostEntry {
    /// WASM module name (matches the import section's module field).
    pub module: &'static str,
    /// WASM function name (matches the import section's name field).
    pub name:   &'static str,
    /// The Rust implementation.
    pub func:   HostFn,
}

// ── The sovereign host function table ────────────────────────────────────────
//
// WASM modules import these as: (import "hammurabi" "request_capability" ...)

pub static HAMMURABI_HOST: &[HostEntry] = &[
    HostEntry { module: "hammurabi", name: "request_capability",  func: host_request_capability  },
    HostEntry { module: "hammurabi", name: "verify_signature",    func: host_verify_signature    },
    HostEntry { module: "hammurabi", name: "log_event",           func: host_log_event           },
    HostEntry { module: "hammurabi", name: "draw_rect",           func: host_draw_rect           },
    HostEntry { module: "hammurabi", name: "draw_text",           func: host_draw_text           },
    HostEntry { module: "hammurabi", name: "get_memory_ptr",      func: host_get_memory_ptr      },
    // Phase δ additions:
    // HostEntry { module: "hammurabi", name: "open_capability",  func: host_open_capability  },
    // HostEntry { module: "hammurabi", name: "send_channel",     func: host_send_channel     },
    // HostEntry { module: "hammurabi", name: "recv_channel",     func: host_recv_channel     },
];

// ── Capability subsystem ─────────────────────────────────────────────────────

/// `request_capability(cap_id: i32) -> i32`
///
/// Ask the kernel to grant a named capability to the calling WASM module.
/// Returns the capability token (non-negative) or -1 if denied.
///
/// Phase γ: unconditionally grants all capabilities (open-world assumption
///           while the CapabilityStore is not yet wired).
/// Phase δ: consults vanguard::CapabilityStore; enforces Article VI.
///
/// Known cap_ids (mirrors vanguard::capability::KnownCap):
///   0 = file-io          (read/write sovereign workspace)
///   1 = network          (outbound HTTP to Venice AI)
///   2 = compilation      (invoke autarch-ide pipeline)
///   3 = ledger-write     (append to genesis MerkleLog)
///   4 = ui-framebuffer   (direct framebuffer access)
///   5 = operator-auth    (authenticate operator session)
fn host_request_capability(
    _instance: &mut Instance,
    args: Vec<Val>,
) -> Result<Vec<Val>, HammurError> {
    let cap_id = args.first().map(|v| v.as_i32()).unwrap_or(-1);
    crate::ffi::debug_print(b"[HOST] request_capability called\0");
    // Phase γ: grant all — return cap_id as token.
    // Phase δ: check CapabilityStore, return -1 if denied.
    Ok(alloc::vec![Val::I32(cap_id)])
}

// ── Cryptographic verification ───────────────────────────────────────────────

/// `verify_signature(data_ptr: i32, data_len: i32, sig_ptr: i32, sig_len: i32,
///                   pk_ptr:  i32, pk_len:  i32) -> i32`
///
/// Verifies an ML-DSA-65 signature over `data` using `pk`.
/// Returns 0 = valid, -1 = forgery or error.
///
/// Phase γ: stub — always returns 0 (trusted environment assumed).
/// Phase δ: reads slices from WASM linear memory, calls
///           krypt_db::SovereignIdentity::verify_detached().
fn host_verify_signature(
    _instance: &mut Instance,
    _args: Vec<Val>,
) -> Result<Vec<Val>, HammurError> {
    crate::ffi::debug_print(b"[HOST] verify_signature called (Phase g stub)\0");
    // Phase δ: validate args count, extract memory slices, call ML-DSA verify.
    Ok(alloc::vec![Val::I32(0)])
}

// ── Ledger / event log ───────────────────────────────────────────────────────

/// `log_event(event_type: i32, data_ptr: i32, data_len: i32)`
///
/// Append a structured event to the sovereign Ledger (genesis::MerkleLog).
/// Phase γ: no-op debug print.
/// Phase δ: append to MerkleLog on disk; zero-trace: no stdout output.
///
/// Known event_types:
///   0 = boot           1 = capability_granted   2 = agent_spawned
///   3 = ui_frame       4 = pipeline_run          5 = signature_verified
fn host_log_event(
    _instance: &mut Instance,
    args: Vec<Val>,
) -> Result<Vec<Val>, HammurError> {
    let _event_type = args.first().map(|v| v.as_i32()).unwrap_or(0);
    crate::ffi::debug_print(b"[HOST] log_event\0");
    Ok(alloc::vec![])
}

// ── Framebuffer ──────────────────────────────────────────────────────────────

/// `draw_rect(x: i32, y: i32, w: i32, h: i32, color_argb: i32)`
///
/// Fill a rectangle in the framebuffer.
/// Phase γ: no-op (no window created yet).
/// Phase δ: writes to the kernel-owned ARGB pixel buffer; blitted each vsync.
fn host_draw_rect(
    _instance: &mut Instance,
    _args: Vec<Val>,
) -> Result<Vec<Val>, HammurError> {
    // Phase δ: validate bounds, write to pixel buf.
    Ok(alloc::vec![])
}

/// `draw_text(x: i32, y: i32, text_ptr: i32, text_len: i32, color_argb: i32)`
///
/// Render a UTF-8 string at pixel position (x, y).
/// Phase γ: no-op.
/// Phase δ: rasterize via ab_glyph (the same font path origami-fe uses),
///          write glyphs into framebuffer.
fn host_draw_text(
    _instance: &mut Instance,
    _args: Vec<Val>,
) -> Result<Vec<Val>, HammurError> {
    // Phase δ: read string from WASM memory, rasterize, blit.
    Ok(alloc::vec![])
}

/// `get_memory_ptr() -> i32`
///
/// Returns the base address of the WASM linear memory as seen from the host.
/// Allows the kernel to pass buffer pointers to the host for zero-copy I/O.
/// Phase γ: returns 0 (memory not yet mapped).
/// Phase δ: returns the real base pointer of Instance::memory as i32.
fn host_get_memory_ptr(
    instance: &mut Instance,
    _args: Vec<Val>,
) -> Result<Vec<Val>, HammurError> {
    let ptr = instance.memory.as_ptr() as i32;
    Ok(alloc::vec![Val::I32(ptr)])
}
