//! Vector math over slices, named after the classic libmvec routines (`vexp`, `vexpf`, ...).
//!
//! Every supported target has its own vector register types and its own Vector Function ABI
//! symbol names (`_ZGV<isa><mask><lanes><params>_<name>`), so each target has its own module.
//! The code is deliberately flat: a slice routine is one loop that loads a register, calls the
//! target's vector symbol, and stores the result, so a compiler sees the vector call directly
//! without layers to inline first. The symbol definitions are per-lane `libm` fallbacks
//! (correct, not fast) that a vector math library or a compiler lowering the symbol replaces.
//! Targets without a module run the scalar loop.

/// aarch64 Advanced SIMD (NEON): ISA letter `n`, unmasked, 128-bit registers.
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
pub mod aarch64_neon;
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
use aarch64_neon as target;

/// x86-64 SSE2, AVX2, and AVX-512F vector implementations.
#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
pub mod x86_64;
#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
use x86_64 as target;

macro_rules! slice_fn {
    ($name:ident, $et:ty, $n:literal, $vt:ident, $kernel:ident, $scalar:path) => {
        /// `y[i] = f(x[i])` for `i < min(x.len(), y.len())`.
        pub fn $name(x: &[$et], y: &mut [$et]) {
            let n = x.len().min(y.len());
            let mut i = 0;
            #[cfg(any(
                all(target_arch = "aarch64", target_feature = "neon"),
                all(target_arch = "x86_64", target_feature = "sse2"),
            ))]
            while i + $n <= n {
                // SAFETY: `i + $n <= n` bounds both reads and writes; unaligned access is fine.
                unsafe {
                    let v = (x.as_ptr().add(i) as *const target::$vt).read_unaligned();
                    (y.as_mut_ptr().add(i) as *mut target::$vt).write_unaligned(target::$kernel(v));
                }
                i += $n;
            }
            while i < n {
                y[i] = $scalar(x[i]);
                i += 1;
            }
        }
    };
}

slice_fn!(vexp, f64, 2, F64x2, exp2l, crate::exp);
slice_fn!(vlog, f64, 2, F64x2, log2l, crate::log);
slice_fn!(vexpf, f32, 4, F32x4, expf4l, crate::expf);
slice_fn!(vlogf, f32, 4, F32x4, logf4l, crate::logf);
