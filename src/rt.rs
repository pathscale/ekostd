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

/// Emits the process entry point for `main_fn`.
///
/// On freestanding `aarch64-unknown-none` with `target_os = "none"`, delegates to
/// `::libc_rs::process_entry!` (emitting `_start`, stack initialization, and panic handler)
/// with `#[allow(unsafe_code)]` so crates with `#![deny(unsafe_code)]` compile cleanly.
/// On hosted targets (when `not(test)`), emits a standard `fn main()` that exits with
/// the outcome code of `main_fn()`.
#[macro_export]
macro_rules! process_entry {
    ($main_fn:path) => {
        #[cfg(all(target_os = "none", target_arch = "aarch64", target_os = "none"))]
        #[allow(unsafe_code)]
        mod _eko_process_entry {
            use super::*;
            ::libc_rs::process_entry!($main_fn);
        }

        #[cfg(not(all(target_os = "none", target_arch = "aarch64", target_os = "none")))]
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

/// Serial fallback for compiler-emitted non-Darwin GEMM parallel dispatch.
///
/// Hosted and single-threaded links resolve `__eko_parallel_for` here, while
/// `unikernel-rs` overrides this weak symbol with its multi-core WFE/SEV barrier.
#[no_mangle]
pub extern "C" fn __eko_parallel_for(
    total_tasks: usize,
    ctx: *const u8,
    worker: extern "C" fn(*const u8, usize),
) {
    let mut task = 0usize;
    while task < total_tasks {
        worker(ctx, task);
        task += 1;
    }
}
