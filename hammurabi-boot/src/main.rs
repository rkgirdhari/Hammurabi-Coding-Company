// hammurabi-boot — Sovereign Entry Point
//
// This is the PE64 entry function. Windows creates the process, the loader
// maps our sections, and execution begins here -- before any CRT, before any
// framework, before any allocator. We are the first Rust code to run.
//
// Sequence:
//   1. Init the sovereign arena allocator (one VirtualAlloc reservation).
//   2. Locate the WASM payload appended to our own EXE tail.
//   3. Parse + instantiate the WASM module.
//   4. Execute `hammurabi-kernel.wasm`'s `_start()` export.
//   5. On clean exit or any error: ExitProcess.
//
// Phase g: WASM payload is absent -- binary exits cleanly after printing a
//           boot-trace message. The runtime infrastructure is fully wired and
//           tested via `cargo test -p hammurabi-boot`.
//
// Phase d: `genesis-packer embed HCC_NLP_IDE.exe hammurabi-kernel.wasm` appends
//           the kernel and patches the trailer; the full boot sequence fires.

#![no_std]
#![no_main]

extern crate alloc;

// Declare modules for the binary.
// `allocator` is declared here (not re-exported from the library) so that
// exactly one #[global_allocator] symbol is present in the final binary.
// The library target omits allocator.rs via cfg(not(test)) and does NOT
// register its own allocator -- only this binary's mod allocator does.
mod allocator;
mod ffi;
mod loader;
mod pe;
mod wasm;

use wasm::{parse, Instance};
use wasm::host::HAMMURABI_HOST;
use hammurabi_boot::HammurError;
use core::panic::PanicInfo;

/// Panic handler for no_std environment.
/// Called when panic! is invoked in a no_std context.
#[panic_handler]
fn panic_handler(_info: &PanicInfo) -> ! {
    ffi::debug_print(b"[PANIC] Sovereign panic - initiating clean shutdown\0");
    unsafe { ffi::ExitProcess(0xDEAD_BEEF) }
}

/// The sovereign entry point.
///
/// MSVC linker convention for GUI-subsystem binaries; set via .cargo/config.toml:
///   /ENTRY:hammurabi_boot_start /SUBSYSTEM:WINDOWS
#[no_mangle]
pub extern "system" fn hammurabi_boot_start() -> ! {
    ffi::debug_print(b"[BOOT] AUTARCH Sovereign - hammurabi-boot v7.0.0\0");
    ffi::debug_print(b"[BOOT] BSM-C v7.0.0 | Zero-Trace | ML-DSA-65\0");

    // Step 1: locate the WASM payload in our own EXE tail.
    let wasm_bytes = match loader::extract_wasm_payload() {
        Ok(Some(b)) => {
            ffi::debug_print(b"[BOOT] WASM payload found - instantiating kernel\0");
            b
        }
        Ok(None) => {
            ffi::debug_print(b"[BOOT] Phase g: no WASM payload - sovereign runtime ready\0");
            // Phase g: no kernel embedded yet -- clean exit.
            unsafe { ffi::ExitProcess(0) }
        }
        Err(e) => {
            boot_error(&e);
            unsafe { ffi::ExitProcess(1) }
        }
    };

    // Step 2: parse the WASM binary.
    let module = match parse(&wasm_bytes) {
        Ok(m)  => m,
        Err(e) => { boot_error(&e); unsafe { ffi::ExitProcess(2) } }
    };
    ffi::debug_print(b"[BOOT] WASM module parsed OK\0");

    // Step 3: instantiate -- allocates linear memory, evaluates data segments.
    let mut instance = match Instance::instantiate(module, HAMMURABI_HOST) {
        Ok(i)  => i,
        Err(e) => { boot_error(&e); unsafe { ffi::ExitProcess(3) } }
    };
    ffi::debug_print(b"[BOOT] WASM instance created OK\0");

    // Step 4: run the module start function (if any), then call _start export.
    if let Err(e) = instance.run_start() {
        boot_error(&e);
        unsafe { ffi::ExitProcess(4) }
    }

    match instance.call_export("_start", alloc::vec![]) {
        Ok(_)  => {
            ffi::debug_print(b"[BOOT] kernel _start() returned - clean exit\0");
            unsafe { ffi::ExitProcess(0) }
        }
        Err(e) => {
            boot_error(&e);
            unsafe { ffi::ExitProcess(5) }
        }
    }
}

/// Print an error and the sovereignty banner, then return for the caller to exit.
fn boot_error(e: &HammurError) {
    ffi::debug_print(b"[BOOT] ERROR: sovereignty violation\0");
    // In Phase d: write error to ledger before dying.
    let _ = e; // Phase g: error detail visible in debugger via the HammurError Debug impl
}

