// hammurabi-boot — Raw Windows FFI
// Only kernel32.dll symbols are in the static import table.
// user32 and dxgi are loaded at runtime via LoadLibraryW / GetProcAddress.
//
// BSM-C v7.0.0: Zero Trace — no CRT, no framework, no import beyond kernel32.

#![allow(non_snake_case)]

use core::ffi::c_void;

// ── Memory constants ────────────────────────────────────────────────────────

pub const MEM_COMMIT:   u32 = 0x0000_1000;
pub const MEM_RESERVE:  u32 = 0x0002_0000;
pub const MEM_RELEASE:  u32 = 0x0000_8000;
pub const PAGE_READWRITE:    u32 = 0x04;
pub const PAGE_EXECUTE_READ: u32 = 0x20;

// ── Static imports — kernel32.dll only ─────────────────────────────────────

#[link(name = "kernel32")]
extern "system" {
    /// Reserve + commit a region of virtual address space.
    pub fn VirtualAlloc(
        lpAddress:         *mut c_void,
        dwSize:            usize,
        flAllocationType:  u32,
        flProtect:         u32,
    ) -> *mut c_void;

    /// Release a virtual allocation.
    pub fn VirtualFree(
        lpAddress:  *mut c_void,
        dwSize:     usize,
        dwFreeType: u32,
    ) -> i32;

    /// Returns the base address of this process's module (our own `.exe` in memory).
    /// Pass null to get the calling module's handle.
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> *mut c_void;

    /// Load a DLL at runtime — used for user32, dxgi (Phase δ).
    pub fn LoadLibraryW(lpLibFileName: *const u16) -> *mut c_void;

    /// Resolve a named export from a runtime-loaded DLL.
    pub fn GetProcAddress(hModule: *mut c_void, lpProcName: *const u8) -> *mut c_void;

    /// Terminate the current process immediately.
    pub fn ExitProcess(uExitCode: u32) -> !;

    /// Write a debug string visible in WinDbg / DebugView (boot-trace feature only).
    pub fn OutputDebugStringA(lpOutputString: *const u8);

    /// Returns the size of the on-disk image of a loaded module.
    /// We use this to locate our WASM tail without parsing the PE manually.
    pub fn GetModuleFileNameW(
        hModule:    *mut c_void,
        lpFilename: *mut u16,
        nSize:      u32,
    ) -> u32;

    /// Open a file for reading (used to re-read our own bytes from disk).
    pub fn CreateFileW(
        lpFileName:            *const u16,
        dwDesiredAccess:       u32,
        dwShareMode:           u32,
        lpSecurityAttributes:  *mut c_void,
        dwCreationDisposition: u32,
        dwFlagsAndAttributes:  u32,
        hTemplateFile:         *mut c_void,
    ) -> *mut c_void;

    pub fn GetFileSizeEx(hFile: *mut c_void, lpFileSize: *mut i64) -> i32;

    pub fn ReadFile(
        hFile:                *mut c_void,
        lpBuffer:             *mut c_void,
        nNumberOfBytesToRead: u32,
        lpNumberOfBytesRead:  *mut u32,
        lpOverlapped:         *mut c_void,
    ) -> i32;

    pub fn CloseHandle(hObject: *mut c_void) -> i32;

    pub fn SetFilePointerEx(
        hFile:            *mut c_void,
        liDistanceToMove: i64,
        lpNewFilePointer: *mut i64,
        dwMoveMethod:     u32,
    ) -> i32;
}

// ── Access constants for CreateFileW ───────────────────────────────────────

pub const GENERIC_READ:      u32 = 0x8000_0000;
pub const FILE_SHARE_READ:   u32 = 0x0000_0001;
pub const OPEN_EXISTING:     u32 = 3;
pub const FILE_SEEK_BEGIN:   u32 = 0;
pub const FILE_SEEK_END:     u32 = 2;
pub const INVALID_HANDLE:    *mut c_void = -1isize as *mut c_void;

// ── Convenience wrappers ────────────────────────────────────────────────────

/// Emit a UTF-8 message to the debug output stream.
/// Only compiled when the `boot-trace` feature is active.
#[cfg(feature = "boot-trace")]
pub fn debug_print(msg: &[u8]) {
    // Ensure null-terminated
    let mut buf = [0u8; 256];
    let len = msg.len().min(255);
    buf[..len].copy_from_slice(&msg[..len]);
    unsafe { OutputDebugStringA(buf.as_ptr()) };
}

#[cfg(not(feature = "boot-trace"))]
#[inline(always)]
pub fn debug_print(_msg: &[u8]) {}

/// Encode a Rust &str as a null-terminated UTF-16 array (stack-allocated, ≤255 chars).
pub fn to_wide_null<const N: usize>(s: &str) -> [u16; N] {
    let mut out = [0u16; N];
    let mut i = 0;
    for c in s.encode_utf16() {
        if i + 1 >= N { break; }
        out[i] = c;
        i += 1;
    }
    out
}
