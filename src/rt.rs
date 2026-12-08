//! Application process entry point (`process_entry!`) and exit outcome conversion (`EntryOutcome`).

/// Trait allowing [`crate::process_entry!`] to accept `()`, `u8`, `i32`, or `Result<(), E>`.
pub trait EntryOutcome {
    /// Converts the entry point return value into a process exit status code.
    fn into_exit_code(self) -> i32;
}

impl EntryOutcome for () {
    #[inline]
    fn into_exit_code(self) -> i32 {
        0
    }
}

impl EntryOutcome for u8 {
    #[inline]
    fn into_exit_code(self) -> i32 {
        self as i32
    }
}

impl EntryOutcome for i32 {
    #[inline]
    fn into_exit_code(self) -> i32 {
        self
    }
}

impl<E> EntryOutcome for core::result::Result<(), E> {
    #[inline]
    fn into_exit_code(self) -> i32 {
        match self {
            Ok(()) => 0,
            Err(_) => 1,
        }
    }
}

use core::sync::atomic::{AtomicUsize, Ordering};

/// Emits the process entry point for `main_fn`.
///
/// On freestanding `aarch64-unknown-none` / `aarch64-unknown-uefi`, delegates to
/// `::libc_rs::process_entry!` (emitting `_start`, stack initialization, and panic handler)
/// with `#[allow(unsafe_code)]` so crates with `#![deny(unsafe_code)]` compile cleanly.
/// On hosted targets (when `not(test)`), emits a standard `fn main()` that exits with
/// the outcome code of `main_fn()`.
#[macro_export]
macro_rules! process_entry {
    ($main_fn:path) => {
        #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
        #[allow(unsafe_code)]
        mod _eko_process_entry {
            use super::*;
            ::libc_rs::process_entry!($main_fn);
        }

        // On Solana sBPF, programs define their own `#[no_mangle] extern "C" fn entrypoint(*mut u8) -> u64`.
        #[cfg(not(any(
            target_os = "solana",
            all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi"))
        )))]
        #[cfg(not(test))]
        #[allow(unsafe_code)]
        fn main() {
            let code = $crate::rt::EntryOutcome::into_exit_code($main_fn());
            if code != 0 {
                $crate::exit(code);
            }
        }
    };
}

pub use crate::process_entry;

/// Hook signature for multi-core parallel-for dispatch (`__eko_parallel_for`).
pub type ParallelForHook = extern "C" fn(usize, *const u8, extern "C" fn(*const u8, usize));

static PARALLEL_FOR_HOOK: AtomicUsize = AtomicUsize::new(0);

/// Registers a multi-core parallel-for dispatch hook invoked by [`__eko_parallel_for`].
#[inline]
pub fn set_parallel_for_hook(hook: ParallelForHook) {
    PARALLEL_FOR_HOOK.store(hook as usize, Ordering::Release);
}

/// Compiler-emitted non-Darwin GEMM parallel dispatch entry point.
///
/// Dispatches to the hook registered via [`set_parallel_for_hook`] when present;
/// otherwise runs the serial fallback loop on the calling thread.
#[inline]
#[no_mangle]
pub extern "C" fn __eko_parallel_for(
    total_tasks: usize,
    ctx: *const u8,
    worker: extern "C" fn(*const u8, usize),
) {
    let raw = PARALLEL_FOR_HOOK.load(Ordering::Acquire);
    if raw != 0 {
        // SAFETY: `PARALLEL_FOR_HOOK` only stores valid `ParallelForHook` function pointers.
        let hook: ParallelForHook = unsafe { core::mem::transmute(raw) };
        hook(total_tasks, ctx, worker)
    } else {
        let mut task = 0usize;
        while task < total_tasks {
            worker(ctx, task);
            task += 1;
        }
    }
}
