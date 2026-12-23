//! CPU target math lowering under `cfg(eko)` (`aarch64`, `x86_64`, `riscv64`).
//!
//! Routes hardware-accelerated primitives (`sqrt`, `sqrt_f32`, `rsqrt_f32`, `recip_f32`)
//! through `core::intrinsics` / inline ops so the CPU backend emits native `fsqrt` /
//! `sqrtss` / `sqrtsd` without function-call overhead, while delegating transcendental
//! functions to deterministic vendored `libm_rs`.

#[inline]
pub fn sqrt(x: f64) -> f64 {
    core::intrinsics::sqrtf64(x)
}

#[inline]
pub fn sqrt_f32(x: f32) -> f32 {
    core::intrinsics::sqrtf32(x)
}

#[inline]
pub fn rsqrt_f32(x: f32) -> f32 {
    1.0 / core::intrinsics::sqrtf32(x)
}

#[inline]
pub fn recip_f32(x: f32) -> f32 {
    1.0 / x
}

#[inline]
pub fn ln(x: f64) -> f64 {
    libm_rs::log(x)
}

#[inline]
pub fn powf(x: f64, y: f64) -> f64 {
    libm_rs::pow(x, y)
}

#[inline]
pub fn floor(x: f64) -> f64 {
    libm_rs::floor(x)
}

#[inline]
pub fn ceil(x: f64) -> f64 {
    libm_rs::ceil(x)
}

#[inline]
pub fn trunc(x: f64) -> f64 {
    libm_rs::trunc(x)
}

#[inline]
pub fn floor_f32(x: f32) -> f32 {
    libm_rs::floorf(x)
}

#[inline]
pub fn ceil_f32(x: f32) -> f32 {
    libm_rs::ceilf(x)
}

#[inline]
pub fn log2(x: f64) -> f64 {
    libm_rs::log2(x)
}

#[inline]
pub fn log2_f32(x: f32) -> f32 {
    libm_rs::log2f(x)
}

#[inline]
pub fn ln_f32(x: f32) -> f32 {
    libm_rs::logf(x)
}

#[inline]
pub fn exp(x: f64) -> f64 {
    libm_rs::exp(x)
}

#[inline]
pub fn exp_f32(x: f32) -> f32 {
    libm_rs::expf(x)
}

#[inline]
pub fn exp2_f32(x: f32) -> f32 {
    libm_rs::exp2f(x)
}

#[inline]
pub fn powf_f32(x: f32, y: f32) -> f32 {
    libm_rs::powf(x, y)
}

#[inline]
pub fn sin_f32(x: f32) -> f32 {
    libm_rs::sinf(x)
}

#[inline]
pub fn cos_f32(x: f32) -> f32 {
    libm_rs::cosf(x)
}

#[cfg_attr(eko, inline(never))]
pub fn sigmoid_f32(x: f32) -> f32 {
    1.0 / (1.0 + exp_f32(-x))
}

#[cfg_attr(eko, inline(never))]
pub fn silu_f32(x: f32) -> f32 {
    x * sigmoid_f32(x)
}

#[cfg_attr(eko, inline(never))]
pub fn tanh_f32(x: f32) -> f32 {
    libm_rs::tanhf(x)
}

#[cfg_attr(eko, inline(never))]
pub fn erf_f32(x: f32) -> f32 {
    libm_rs::erff(x)
}
