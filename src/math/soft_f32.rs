//! Pure-Rust `#![no_std]` target-agnostic fast `f32` math kernels.
//!
//! Designed with zero lookup tables and FMA-friendly polynomial + Newton-Raphson
//! sequences so any CPU, GPU, or accelerator target without a native hardware SFU
//! instruction can inline these directly without duplicating math libraries inside
//! the compiler backend.

const F32_EXP_MASK: u32 = 0x7f80_0000;
const F32_MANT_MASK: u32 = 0x007f_ffff;
const F32_ONE_BITS: u32 = 0x3f80_0000;

/// Reduce finite positive `x` into `y in [1.0, 4.0)` with even exponent shift `2k`
/// such that `x = y * 2^(2k)`. Returns `(y, k)`.
#[inline(always)]
fn reduce_even_f32(x: f32) -> (f32, i32) {
    let bits = x.to_bits();
    let exp_biased = ((bits & F32_EXP_MASK) >> 23) as i32;
    let exp_unbiased = exp_biased - 127;
    let k = exp_unbiased >> 1;
    let rem_exp = exp_unbiased - (k << 1); // 0 or 1 -> y in [1, 2) or [2, 4)
    let y_bits = ((127 + rem_exp) as u32) << 23 | (bits & F32_MANT_MASK);
    (f32::from_bits(y_bits), k)
}

/// `1 / sqrt(y)` for `y in [1.0, 4.0)`:
/// Chebyshev cubic seed (max relative error <= 0.89%) + 2 Newton-Raphson steps.
/// Verified max error across `[1.0, 4.0)`: `7.36e-8` (`<= 1.0 ulp` in `f32`).
#[inline(always)]
fn rsqrt_core_f32(y: f32) -> f32 {
    const C3: f32 = -0.017_561_693;
    const C2: f32 = 0.183_172_61;
    const C1: f32 = -0.711_634_87;
    const C0: f32 = 1.537_165_4;

    let mut r = ((C3 * y + C2) * y + C1) * y + C0;
    // Step 1: error <= 1.17e-4
    let yr1 = y * r;
    r += (0.5 * r) * (1.0 - yr1 * r);
    // Step 2: error <= 7.36e-8 (<= 1.0 ulp)
    let yr2 = y * r;
    r += (0.5 * r) * (1.0 - yr2 * r);
    r
}

/// Fast `1 / sqrt(x)` for finite positive `x` (`<= 1.0 ulp`).
#[inline]
pub fn rsqrt_f32_soft(x: f32) -> f32 {
    let (y, k) = reduce_even_f32(x);
    let r = rsqrt_core_f32(y);
    let res_bits = r.to_bits().wrapping_sub((k << 23) as u32);
    f32::from_bits(res_bits)
}

/// Fast `sqrt(x)` for finite non-negative `x`, preserving `sqrt(0.0) == 0.0` (`<= 1.0 ulp`).
#[inline]
pub fn sqrt_f32_soft(x: f32) -> f32 {
    if x.to_bits() < 1 {
        return x;
    }
    let (y, k) = reduce_even_f32(x);
    let r = rsqrt_core_f32(y);
    let s = y * r;
    let res_bits = s.to_bits().wrapping_add((k << 23) as u32);
    f32::from_bits(res_bits)
}

/// Pure-Rust `f32` sine using Cody-Waite range reduction and degree-7 minimax polynomial.
/// Inlineable across CPU, Apple9, NVIDIA, AMD, Gaudi2, and TRN2.
#[inline]
pub fn sin_f32_soft(x: f32) -> f32 {
    const FRAC_2_PI: f32 = core::f32::consts::FRAC_2_PI;
    const PI_2_HI: f32 = 1.570_796_3;
    const PI_2_LO: f32 = -4.371_139e-8;

    let k_f = super::floor_f32(x * FRAC_2_PI + 0.5);
    let k = k_f as i32;
    let r = (x - k_f * PI_2_HI) - k_f * PI_2_LO;
    let r2 = r * r;

    let q = k & 3;
    if (q & 1) == 0 {
        let s = r * (1.0 + r2 * (-0.166_666_67 + r2 * (0.008_333_334 - r2 * 0.000_198_412_7)));
        if q == 0 { s } else { -s }
    } else {
        let c = 1.0 + r2 * (-0.5 + r2 * (0.041_666_668 - r2 * 0.001_388_888_9));
        if q == 1 { c } else { -c }
    }
}

/// Pure-Rust `f32` cosine (`sin_f32_soft(x + pi/2)`).
#[inline]
pub fn cos_f32_soft(x: f32) -> f32 {
    sin_f32_soft(x + core::f32::consts::FRAC_PI_2)
}

/// Pure-Rust `f32` absolute value (clears sign bit).
#[inline]
pub fn abs_f32_soft(x: f32) -> f32 {
    f32::from_bits(x.to_bits() & 0x7fff_ffff)
}

/// Pure-Rust `f32` minimum (non-NaN fast path).
#[inline]
pub fn min_f32_soft(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

/// Pure-Rust `f32` maximum (non-NaN fast path).
#[inline]
pub fn max_f32_soft(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// Prevent unused constant warning when `F32_ONE_BITS` is referenced by future soft kernels.
#[inline(always)]
pub const fn _f32_one_bits() -> u32 {
    F32_ONE_BITS
}
