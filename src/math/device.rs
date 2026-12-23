//! Unified ENZO GPU / accelerator math lowering (`cfg(enzo)`).
//!
//! Device backends (`apple9`, `nvidia_sass`, `amd_cdna`, `gaudi2`, `neuron`)
//! recognize canonical intrinsic / libm symbols emitted here:
//!
//! | Function | Apple9 | NVIDIA SASS | AMD CDNA | Gaudi2 | TRN2 (Neuron) |
//! |---|---|---|---|---|---|
//! | `sqrt_f32` | `f32_sqrt[_relaxed]` | `MUFU.SQRT` | `v_rsq+v_rcp` | `MapUnary::Sqrt` | `Activation::Sqrt` |
//! | `rsqrt_f32` | `f32_rsqrt[_relaxed]` | `MUFU.RSQ` | `v_rsq_f32` | `MapUnary::Rsqrt` | `Activation::Rsqrt` |
//! | `exp_f32` | `exp2(x*log2e)` | SFU / libm | `v_mul+v_exp` | `MapUnary::Exp` | `Activation::Exp` |
//! | `exp2_f32` | `EXP2_R0` | SFU / libm | `v_exp_f32` | `MapUnary::Exp` | `Activation::Exp` |
//! | `ln_f32` | `f32_ln` | SFU / libm | libm / soft | `MapUnary::Ln` | `Activation::Ln` |
//! | `sin_f32` / `cos_f32` | `soft_f32` | `soft_f32` | `v_sin`/`v_cos` or `soft_f32` | `soft_f32` | `soft_f32` |
//!
//! Adding a new device-specific override only requires gating that function here
//! (or routing it to `super::soft_f32`) without duplicating math libraries across
//! compiler backends.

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

#[inline]
pub fn rsqrt_f32(x: f32) -> f32 {
    1.0 / sqrt_f32(x)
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
    super::soft_f32::sin_f32_soft(x)
}

#[inline]
pub fn cos_f32(x: f32) -> f32 {
    super::soft_f32::cos_f32_soft(x)
}

#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn sigmoid_f32(x: f32) -> f32 {
    1.0 / (1.0 + exp_f32(-x))
}

#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn silu_f32(x: f32) -> f32 {
    x * sigmoid_f32(x)
}

#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn tanh_f32(x: f32) -> f32 {
    libm_rs::tanhf(x)
}

#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn erf_f32(x: f32) -> f32 {
    libm_rs::erff(x)
}
