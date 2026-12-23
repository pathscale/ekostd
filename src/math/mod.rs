//! Unified multi-target math library for `ekostd` (CPU, ENZO GPUs/accelerators,
//! and portable `no_std` targets).
//!
//! Architecture:
//! - [`device`] (`cfg(enzo)`): canonical ENZO device intrinsic & pure-Rust fast-math
//!   dispatch for Apple9, NVIDIA SASS, AMD CDNA, Gaudi2, and TRN2.
//! - [`cpu`] (`cfg(all(not(enzo), eko))`): native CPU hardware intrinsics (`fsqrt`,
//!   `sqrtss`, `sqrtsd`) + inline `rsqrt_f32`/`recip_f32` + deterministic `libm_rs`.
//! - [`fallback`] (`cfg(not(any(enzo, eko)))`): deterministic pure-Rust `libm_rs`
//!   for host `rustc`, `uefi`, and bare-metal targets.
//! - [`soft_f32`]: reusable zero-LUT pure-Rust `f32` kernels (`rsqrt`, `sqrt`, `sin`,
//!   `cos`, `abs`, `min`, `max`) shared by any target lacking a hardware SFU op.

pub mod soft_f32;

#[cfg(enzo)]
mod device;
#[cfg(all(not(enzo), eko))]
mod cpu;
#[cfg(not(any(enzo, eko)))]
mod fallback;

#[cfg(enzo)]
use device as imp;
#[cfg(all(not(enzo), eko))]
use cpu as imp;
#[cfg(not(any(enzo, eko)))]
use fallback as imp;

pub use imp::{
    ceil, ceil_f32, cos_f32, erf_f32, exp, exp2_f32, exp_f32, floor, floor_f32, ln, ln_f32, log2,
    log2_f32, powf, powf_f32, recip_f32, rsqrt_f32, sigmoid_f32, silu_f32, sin_f32, sqrt,
    sqrt_f32, tanh_f32, trunc,
};

pub use soft_f32::{abs_f32_soft as abs_f32, max_f32_soft as max_f32, min_f32_soft as min_f32};

/// `x` raised to an integer power `n`.
pub fn powi(mut x: f64, n: i32) -> f64 {
    let recip = n < 0;
    let mut exp_u = n.unsigned_abs();
    let mut r = 1.0_f64;
    while exp_u != 0 {
        if (exp_u & 1) != 0 {
            r *= x;
        }
        exp_u >>= 1;
        if exp_u != 0 {
            x *= x;
        }
    }
    if recip { 1.0 / r } else { r }
}

/// `x` raised to an integer power `n` (`f32`).
pub fn powi_f32(mut x: f32, n: i32) -> f32 {
    let recip = n < 0;
    let mut exp_u = n.unsigned_abs();
    let mut r = 1.0_f32;
    while exp_u != 0 {
        if (exp_u & 1) != 0 {
            r *= x;
        }
        exp_u >>= 1;
        if exp_u != 0 {
            x *= x;
        }
    }
    if recip { 1.0 / r } else { r }
}
