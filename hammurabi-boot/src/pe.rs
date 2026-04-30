// hammurabi-boot — PE64 Magic Trailer
//
// The WASM payload is appended to the EXE after the last PE section.
// A 24-byte trailer at the very end of the file identifies it:
//
//   [0..8]   MAGIC  — b"HAMM\xB0\x07\x00\x00" (Hammurabi + boot sentinel)
//   [8..16]  offset — u64 LE: byte offset from start of file to WASM blob
//   [16..24] length — u64 LE: byte length of WASM blob
//
// Build process (Phase δ):
//   pass 1 — compile EXE with zero-filled trailer
//   embed   — `cargo run -p genesis-packer -- embed HCC_NLP_IDE.exe hammurabi-kernel.wasm`
//             patches the offset+length fields and appends the WASM bytes
//   pass 2  — genesis seal embeds the final SHA-3-256 of the complete binary
//
// In Phase γ the trailer is absent (the binary ships as a pure Rust EXE);
// `loader::extract_wasm_payload` returns `None` in that case and the bootloader
// prints a diagnostic and exits cleanly.

pub const TRAILER_MAGIC: &[u8; 8] = b"HAMM\xB0\x07\x00\x00";
pub const TRAILER_LEN:   usize    = 24; // magic(8) + offset(8) + length(8)

/// Parsed WASM trailer located in the binary's tail.
#[derive(Debug, Clone, Copy)]
pub struct WasmTrailer {
    /// Byte offset from the start of the file to the WASM blob.
    pub wasm_offset: u64,
    /// Byte length of the WASM blob.
    pub wasm_length: u64,
}

impl WasmTrailer {
    /// Parse a 24-byte trailer slice.
    /// Returns `None` if the magic sentinel does not match.
    pub fn parse(tail: &[u8; 24]) -> Option<Self> {
        if &tail[0..8] != TRAILER_MAGIC {
            return None;
        }
        let wasm_offset = u64::from_le_bytes(tail[8..16].try_into().ok()?);
        let wasm_length = u64::from_le_bytes(tail[16..24].try_into().ok()?);
        Some(Self { wasm_offset, wasm_length })
    }
}
