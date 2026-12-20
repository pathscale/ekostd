//! Pure-Rust IEEE-754 math routines backed by vendored `libm` 0.2.16.
//!
//! Every target (`macos`, `linux`, `uefi`, `none`, and ENZO device fallbacks) uses the same
//! `libm` implementation for deterministic bit results with zero system C `libm` imports.
//! Under `cfg(eko)`, `sqrt` and `sqrt_f32` route through `core::intrinsics::sqrtf64` /
//! `sqrtf32` so hardware `fsqrt` / `sqrtsd` / `sqrtss` instructions are emitted where available.

/// The natural logarithm.
#[inline]
pub fn ln(x: f64) -> f64 {
    libm_rs::log(x)
}

/// `x` raised to `y`.
#[inline]
pub fn powf(x: f64, y: f64) -> f64 {
    libm_rs::pow(x, y)
}

/// The largest integer not above `x`, as `f64::floor` would give it with `std`.
#[inline]
pub fn floor(x: f64) -> f64 {
    libm_rs::floor(x)
}

/// The smallest integer not below `x`, as `f64::ceil` would give it with `std`.
#[inline]
pub fn ceil(x: f64) -> f64 {
    libm_rs::ceil(x)
}

/// `x` with its fractional part dropped, rounding toward zero, as `f64::trunc` would.
#[inline]
pub fn trunc(x: f64) -> f64 {
    libm_rs::trunc(x)
}

/// The non-negative square root of `x`, rounded to nearest-even under IEEE-754.
#[inline]
pub fn sqrt(x: f64) -> f64 {
    #[cfg(eko)]
    {
        core::intrinsics::sqrtf64(x)
    }
    #[cfg(not(eko))]
    {
        libm_rs::sqrt(x)
    }
}

/// The non-negative square root of `x` (`f32`), rounded to nearest-even under IEEE-754.
#[inline]
pub fn sqrt_f32(x: f32) -> f32 {
    #[cfg(eko)]
    {
        core::intrinsics::sqrtf32(x)
    }
    #[cfg(not(eko))]
    {
        libm_rs::sqrtf(x)
    }
}

/// The largest integer not above `x` (`f32`).
#[inline]
pub fn floor_f32(x: f32) -> f32 {
    libm_rs::floorf(x)
}

/// The smallest integer not below `x` (`f32`).
#[inline]
pub fn ceil_f32(x: f32) -> f32 {
    libm_rs::ceilf(x)
}

/// The base-2 logarithm of `x`.
#[inline]
pub fn log2(x: f64) -> f64 {
    libm_rs::log2(x)
}

/// The base-2 logarithm of `x` (`f32`).
#[inline]
pub fn log2_f32(x: f32) -> f32 {
    libm_rs::log2f(x)
}

/// The natural logarithm of `x` (`f32`).
#[inline]
pub fn ln_f32(x: f32) -> f32 {
    libm_rs::logf(x)
}

/// The exponential `e^x`.
#[inline]
pub fn exp(x: f64) -> f64 {
    libm_rs::exp(x)
}

/// The exponential `e^x` (`f32`).
#[inline]
pub fn exp_f32(x: f32) -> f32 {
    libm_rs::expf(x)
}

/// The base-2 exponential `2^x` (`f32`).
#[inline]
pub fn exp2_f32(x: f32) -> f32 {
    libm_rs::exp2f(x)
}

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

/// `x` raised to `y` (`f32`).
#[inline]
pub fn powf_f32(x: f32, y: f32) -> f32 {
    libm_rs::powf(x, y)
}

/// The logistic sigmoid `1 / (1 + e^-x)` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn sigmoid_f32(x: f32) -> f32 {
    1.0 / (1.0 + exp_f32(-x))
}

/// The SiLU (Swish) activation `x * sigmoid(x)` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn silu_f32(x: f32) -> f32 {
    x * sigmoid_f32(x)
}

/// The reciprocal square root `1 / sqrt(x)` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn rsqrt_f32(x: f32) -> f32 {
    1.0 / sqrt_f32(x)
}

/// The reciprocal `1 / x` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn recip_f32(x: f32) -> f32 {
    1.0 / x
}

/// The hyperbolic tangent `tanh(x)` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn tanh_f32(x: f32) -> f32 {
    libm_rs::tanhf(x)
}

/// The Gauss error function `erf(x)` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn erf_f32(x: f32) -> f32 {
    libm_rs::erff(x)
}
