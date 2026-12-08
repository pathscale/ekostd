//! Solana sBPF V3 runtime primitives: syscalls, bump allocator, logging, and abort.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::ptr;

const HEAP_START: usize = 0x3_0000_0000;
const HEAP_LEN: usize = 32_768;
const HEAP_END: usize = HEAP_START + HEAP_LEN;

/// Raw Solana sBPF VM syscalls.
pub mod syscalls {
    unsafe extern "C" {
        pub fn sol_log_(message: *const u8, len: u64);
        pub fn sol_memcpy_(dst: *mut u8, src: *const u8, n: u64);
        pub fn sol_memmove_(dst: *mut u8, src: *const u8, n: u64);
        pub fn sol_memset_(s: *mut u8, c: u8, n: u64);
        pub fn sol_memcmp_(s1: *const u8, s2: *const u8, n: u64, result: *mut i32);
        pub fn abort() -> !;
    }
}

struct Cursor(UnsafeCell<usize>);

// SAFETY: Solana sBPF executes on a single thread.
unsafe impl Sync for Cursor {}

static CURSOR: Cursor = Cursor(UnsafeCell::new(HEAP_START));

/// Monotonic bump allocator over the fixed Solana sBPF heap region.
pub struct Bump;

unsafe impl GlobalAlloc for Bump {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let mask = layout.align() - 1;
        let cursor = unsafe { *CURSOR.0.get() };
        let aligned = match cursor.checked_add(mask) {
            Some(v) => v & !mask,
            None => return ptr::null_mut(),
        };
        let end = match aligned.checked_add(layout.size()) {
            Some(v) => v,
            None => return ptr::null_mut(),
        };
        if end > HEAP_END {
            return ptr::null_mut();
        }
        unsafe { *CURSOR.0.get() = end };
        aligned as *mut u8
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // The heap region starts zeroed and memory is never reused, so fresh blocks are zero.
        unsafe { self.alloc(layout) }
    }

    #[inline]
    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}

    #[inline]
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if new_size <= layout.size() {
            return ptr;
        }
        let addr = ptr as usize;
        let cursor = unsafe { *CURSOR.0.get() };
        if addr.checked_add(layout.size()) == Some(cursor) {
            let new_end = match addr.checked_add(new_size) {
                Some(v) => v,
                None => return ptr::null_mut(),
            };
            if new_end > HEAP_END {
                return ptr::null_mut();
            }
            unsafe { *CURSOR.0.get() = new_end };
            return ptr;
        }
        let new_layout = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        let new_ptr = unsafe { self.alloc(new_layout) };
        if !new_ptr.is_null() {
            unsafe { ptr::copy_nonoverlapping(ptr, new_ptr, layout.size()) };
        }
        new_ptr
    }
}

/// Write `bytes` to the Solana runtime log in a single `sol_log_` call.
#[inline]
pub fn log(bytes: &[u8]) {
    unsafe { syscalls::sol_log_(bytes.as_ptr(), bytes.len() as u64) }
}

/// Terminate execution immediately via the Solana `abort` syscall.
#[inline]
pub fn abort() -> ! {
    unsafe { syscalls::abort() }
}
