// hammurabi-boot — Sovereign Allocator
//
// A single-arena bump allocator backed by one VirtualAlloc reservation.
// Deallocation is a no-op: the kernel runs to completion; the OS reclaims
// all pages on ExitProcess.  No fragmentation, no GC, no runtime overhead.
//
// Phase δ: replace with a slab allocator for long-running kernel sessions.
//
// Not compiled when running under `cargo test` — the test harness provides
// the default std allocator, and we must not double-register a #[global_allocator].

#![cfg(not(test))]

use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicUsize, Ordering};
use core::ptr;

use crate::ffi::{VirtualAlloc, MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE};

// 64 MB arena — enough for the WASM kernel + UI module + working set.
// Phase δ: tune based on profiled peak heap usage.
const ARENA_SIZE: usize = 64 * 1024 * 1024;

struct SovereignArena {
    base:   AtomicUsize,  // base address of the arena (set once at first use)
    cursor: AtomicUsize,  // current bump pointer (byte offset from base)
}

impl SovereignArena {
    const fn new() -> Self {
        Self {
            base:   AtomicUsize::new(0),
            cursor: AtomicUsize::new(0),
        }
    }

    /// Lazily reserve + commit the arena on the first allocation.
    fn ensure_init(&self) {
        if self.base.load(Ordering::Relaxed) == 0 {
            let ptr = unsafe {
                VirtualAlloc(
                    ptr::null_mut(),
                    ARENA_SIZE,
                    MEM_COMMIT | MEM_RESERVE,
                    PAGE_READWRITE,
                )
            };
            if ptr.is_null() {
                // OOM during boot is unrecoverable.
                unsafe { crate::ffi::ExitProcess(0xDEAD_B007) }
            }
            // Store once; if another thread races (there are none in Phase γ) the
            // second VirtualAlloc leaks harmlessly — the first stored base wins.
            let _ = self.base.compare_exchange(
                0, ptr as usize,
                Ordering::Release, Ordering::Relaxed,
            );
        }
    }
}

unsafe impl GlobalAlloc for SovereignArena {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.ensure_init();

        let base  = self.base.load(Ordering::Relaxed);
        let align = layout.align();
        let size  = layout.size();

        // Bump with alignment using a CAS loop so we're safe if ever multi-threaded.
        loop {
            let cur   = self.cursor.load(Ordering::Relaxed);
            let start = (base + cur + align - 1) & !(align - 1); // next aligned addr
            let end   = start - base + size;                       // new cursor offset

            if end > ARENA_SIZE {
                // Allocation exceeds arena — panic or exit.
                #[cfg(feature = "boot-trace")]
                crate::ffi::debug_print(b"[BOOT] OOM: arena exhausted\0");
                return ptr::null_mut();
            }

            match self.cursor.compare_exchange_weak(
                cur, end,
                Ordering::AcqRel, Ordering::Relaxed,
            ) {
                Ok(_)  => return start as *mut u8,
                Err(_) => continue, // retry
            }
        }
    }

    #[inline]
    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // Intentional no-op: bump allocator, lifetime = process lifetime.
    }
}

#[global_allocator]
static SOVEREIGN_ALLOC: SovereignArena = SovereignArena::new();
