// hammurabi-boot — WASM Payload Extractor
//
// Locates our own EXE file on disk, seeks to the trailer (last 24 bytes),
// validates the HAMM magic, then reads the WASM blob into a heap Vec<u8>.
//
// Design:  we re-read from disk rather than mapping our own in-memory PE image
// because Windows may load the image at a non-file-aligned address, and the
// tail WASM blob sits outside the mapped image size declared in the PE header.
// Disk reads are the only reliable way to access appended data on all Windows versions.

use alloc::vec::Vec;

use crate::ffi::{
    debug_print,
    GetModuleFileNameW, CreateFileW, GetFileSizeEx, ReadFile,
    SetFilePointerEx, CloseHandle,
    GENERIC_READ, FILE_SHARE_READ, OPEN_EXISTING, FILE_SEEK_BEGIN,
    INVALID_HANDLE,
};
use crate::pe::{WasmTrailer, TRAILER_LEN};
use crate::HammurError;

/// Locate and read the embedded WASM blob from our own EXE tail.
///
/// Returns `Ok(None)` if no trailer is present (Phase γ bare binary).
/// Returns `Ok(Some(bytes))` when the WASM blob is successfully extracted.
/// Returns `Err` on any I/O failure.
pub fn extract_wasm_payload() -> Result<Option<Vec<u8>>, HammurError> {
    // ── Step 1: resolve our own path ────────────────────────────────────────
    let mut path_buf = [0u16; 512];
    let len = unsafe {
        GetModuleFileNameW(
            core::ptr::null_mut(), // null → our own module
            path_buf.as_mut_ptr(),
            path_buf.len() as u32,
        )
    };
    if len == 0 {
        return Err(HammurError::OsError("GetModuleFileNameW failed"));
    }

    // ── Step 2: open the file for reading ───────────────────────────────────
    let hfile = unsafe {
        CreateFileW(
            path_buf.as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ,
            core::ptr::null_mut(),
            OPEN_EXISTING,
            0,
            core::ptr::null_mut(),
        )
    };
    if hfile == INVALID_HANDLE {
        return Err(HammurError::OsError("CreateFileW failed"));
    }

    let result = read_wasm_from_handle(hfile);
    unsafe { CloseHandle(hfile) };
    result
}

fn read_wasm_from_handle(hfile: *mut core::ffi::c_void) -> Result<Option<Vec<u8>>, HammurError> {
    // ── Step 3: get file size ────────────────────────────────────────────────
    let mut file_size: i64 = 0;
    let ok = unsafe { GetFileSizeEx(hfile, &mut file_size) };
    if ok == 0 || file_size < TRAILER_LEN as i64 {
        return Ok(None); // too small to have a trailer
    }

    // ── Step 4: read the 24-byte trailer from the end ───────────────────────
    let trailer_pos = file_size - TRAILER_LEN as i64;
    let ok = unsafe {
        SetFilePointerEx(hfile, trailer_pos, core::ptr::null_mut(), FILE_SEEK_BEGIN)
    };
    if ok == 0 {
        return Err(HammurError::OsError("SetFilePointerEx to trailer failed"));
    }

    let mut tail = [0u8; 24];
    let mut read = 0u32;
    let ok = unsafe {
        ReadFile(
            hfile,
            tail.as_mut_ptr() as *mut _,
            24,
            &mut read,
            core::ptr::null_mut(),
        )
    };
    if ok == 0 || read != 24 {
        return Ok(None);
    }

    // ── Step 5: validate magic + parse trailer ───────────────────────────────
    let trailer = match WasmTrailer::parse(&tail) {
        Some(t) => t,
        None => {
            debug_print(b"[BOOT] no WASM trailer - Phase g bare binary\0");
            return Ok(None);
        }
    };

    // Sanity-check: blob must fit within the file before the trailer.
    let blob_end = trailer.wasm_offset + trailer.wasm_length;
    if blob_end > trailer_pos as u64 {
        return Err(HammurError::CorruptTrailer);
    }

    // ── Step 6: read the WASM blob ───────────────────────────────────────────
    let ok = unsafe {
        SetFilePointerEx(
            hfile,
            trailer.wasm_offset as i64,
            core::ptr::null_mut(),
            FILE_SEEK_BEGIN,
        )
    };
    if ok == 0 {
        return Err(HammurError::OsError("SetFilePointerEx to WASM blob failed"));
    }

    let wasm_len = trailer.wasm_length as usize;
    let mut wasm = alloc::vec![0u8; wasm_len];
    let mut read = 0u32;
    let mut remaining = wasm_len;
    let mut offset = 0usize;

    while remaining > 0 {
        let chunk = remaining.min(u32::MAX as usize) as u32;
        let ok = unsafe {
            ReadFile(
                hfile,
                wasm[offset..].as_mut_ptr() as *mut _,
                chunk,
                &mut read,
                core::ptr::null_mut(),
            )
        };
        if ok == 0 || read == 0 {
            return Err(HammurError::OsError("ReadFile truncated on WASM blob"));
        }
        offset    += read as usize;
        remaining -= read as usize;
    }

    debug_print(b"[BOOT] WASM payload extracted OK\0");
    Ok(Some(wasm))
}
