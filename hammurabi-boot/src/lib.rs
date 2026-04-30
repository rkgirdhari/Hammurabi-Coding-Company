// hammurabi-boot — Library root
//
// Exposes the WASM decoder + runtime as a testable library.
// The #[no_std] constraint applies only to the binary target (main.rs).
// This lib target is std-compatible so `cargo test` works without a custom allocator.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

// ── Public modules ────────────────────────────────────────────────────────────

pub mod ffi;
pub mod pe;
pub mod loader;
pub mod wasm;

// Allocator is NOT exposed from lib.rs to avoid double-registration.
// Only the binary target (main.rs) includes the allocator module.
// Tests use the default std allocator.

// ── Error type ────────────────────────────────────────────────────────────────

use alloc::string::String;

#[derive(Debug)]
pub enum HammurError {
    /// WASM magic bytes are wrong.
    WasmMagic,
    /// WASM version is not 1.
    WasmVersion,
    /// Binary decoding error with a description.
    WasmDecode(String),
    /// Unexpected end of input during decode.
    WasmUnexpectedEof,
    /// Execution hit an `unreachable` instruction.
    Unreachable,
    /// Value stack underflow.
    StackUnderflow,
    /// Division by zero.
    DivisionByZero,
    /// Memory access out of bounds.
    MemoryOutOfBounds,
    /// Table access out of bounds.
    TableOutOfBounds,
    /// Export name not found in module.
    ExportNotFound,
    /// Import could not be resolved to a host function.
    UnresolvedImport,
    /// Call stack exceeded MAX_CALL_DEPTH.
    CallStackOverflow,
    /// Instruction opcode not supported by the sovereign runtime.
    UnsupportedInstruction(u8),
    /// PE trailer magic bytes are valid but offset/length are corrupt.
    CorruptTrailer,
    /// Windows API returned an error.
    OsError(&'static str),
}

impl core::fmt::Display for HammurError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::WasmMagic                    => write!(f, "invalid WASM magic"),
            Self::WasmVersion                  => write!(f, "unsupported WASM version"),
            Self::WasmDecode(s)                => write!(f, "WASM decode error: {s}"),
            Self::WasmUnexpectedEof            => write!(f, "unexpected EOF in WASM binary"),
            Self::Unreachable                  => write!(f, "WASM unreachable trap"),
            Self::StackUnderflow               => write!(f, "value stack underflow"),
            Self::DivisionByZero               => write!(f, "integer division by zero"),
            Self::MemoryOutOfBounds            => write!(f, "linear memory out of bounds"),
            Self::TableOutOfBounds             => write!(f, "table index out of bounds"),
            Self::ExportNotFound               => write!(f, "WASM export not found"),
            Self::UnresolvedImport             => write!(f, "unresolved WASM import"),
            Self::CallStackOverflow            => write!(f, "WASM call stack overflow"),
            Self::UnsupportedInstruction(op)   => write!(f, "unsupported opcode {op:#04x}"),
            Self::CorruptTrailer               => write!(f, "WASM trailer is corrupt"),
            Self::OsError(msg)                 => write!(f, "OS error: {msg}"),
        }
    }
}
