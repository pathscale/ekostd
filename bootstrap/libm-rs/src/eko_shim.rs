//! Thin C-ABI export shim over `crate::math`.
//!
//! All entry points use the `__eko_libm_` prefix to avoid duplicate symbols or
//! interposition with host system `libm` / `libSystem`.

// f32 entry points

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_expf(x: f32) -> f32 {
    crate::math::expf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_exp2f(x: f32) -> f32 {
    crate::math::exp2f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_expm1f(x: f32) -> f32 {
    crate::math::expm1f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_logf(x: f32) -> f32 {
    crate::math::logf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_log2f(x: f32) -> f32 {
    crate::math::log2f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_log10f(x: f32) -> f32 {
    crate::math::log10f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_log1pf(x: f32) -> f32 {
    crate::math::log1pf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_powf(x: f32, y: f32) -> f32 {
    crate::math::powf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_sinf(x: f32) -> f32 {
    crate::math::sinf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_cosf(x: f32) -> f32 {
    crate::math::cosf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_tanf(x: f32) -> f32 {
    crate::math::tanf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_asinf(x: f32) -> f32 {
    crate::math::asinf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_acosf(x: f32) -> f32 {
    crate::math::acosf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_atanf(x: f32) -> f32 {
    crate::math::atanf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_atan2f(y: f32, x: f32) -> f32 {
    crate::math::atan2f(y, x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_sinhf(x: f32) -> f32 {
    crate::math::sinhf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_coshf(x: f32) -> f32 {
    crate::math::coshf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_tanhf(x: f32) -> f32 {
    crate::math::tanhf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_cbrtf(x: f32) -> f32 {
    crate::math::cbrtf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_hypotf(x: f32, y: f32) -> f32 {
    crate::math::hypotf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_erff(x: f32) -> f32 {
    crate::math::erff(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_fmodf(x: f32, y: f32) -> f32 {
    crate::math::fmodf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_rintf(x: f32) -> f32 {
    crate::math::rintf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_roundf(x: f32) -> f32 {
    crate::math::roundf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_roundevenf(x: f32) -> f32 {
    crate::math::roundevenf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_floorf(x: f32) -> f32 {
    crate::math::floorf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_ceilf(x: f32) -> f32 {
    crate::math::ceilf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_truncf(x: f32) -> f32 {
    crate::math::truncf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_fmaf(x: f32, y: f32, z: f32) -> f32 {
    crate::math::fmaf(x, y, z)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_sqrtf(x: f32) -> f32 {
    crate::math::sqrtf(x)
}

// f64 entry points

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_exp(x: f64) -> f64 {
    crate::math::exp(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_exp2(x: f64) -> f64 {
    crate::math::exp2(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_expm1(x: f64) -> f64 {
    crate::math::expm1(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_log(x: f64) -> f64 {
    crate::math::log(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_log2(x: f64) -> f64 {
    crate::math::log2(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_log10(x: f64) -> f64 {
    crate::math::log10(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_log1p(x: f64) -> f64 {
    crate::math::log1p(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_pow(x: f64, y: f64) -> f64 {
    crate::math::pow(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_sin(x: f64) -> f64 {
    crate::math::sin(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_cos(x: f64) -> f64 {
    crate::math::cos(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_tan(x: f64) -> f64 {
    crate::math::tan(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_asin(x: f64) -> f64 {
    crate::math::asin(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_acos(x: f64) -> f64 {
    crate::math::acos(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_atan(x: f64) -> f64 {
    crate::math::atan(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_atan2(y: f64, x: f64) -> f64 {
    crate::math::atan2(y, x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_sinh(x: f64) -> f64 {
    crate::math::sinh(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_cosh(x: f64) -> f64 {
    crate::math::cosh(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_tanh(x: f64) -> f64 {
    crate::math::tanh(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_cbrt(x: f64) -> f64 {
    crate::math::cbrt(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_hypot(x: f64, y: f64) -> f64 {
    crate::math::hypot(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_erf(x: f64) -> f64 {
    crate::math::erf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_fmod(x: f64, y: f64) -> f64 {
    crate::math::fmod(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_rint(x: f64) -> f64 {
    crate::math::rint(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_round(x: f64) -> f64 {
    crate::math::round(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_roundeven(x: f64) -> f64 {
    crate::math::roundeven(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_floor(x: f64) -> f64 {
    crate::math::floor(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_ceil(x: f64) -> f64 {
    crate::math::ceil(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_trunc(x: f64) -> f64 {
    crate::math::trunc(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_fma(x: f64, y: f64, z: f64) -> f64 {
    crate::math::fma(x, y, z)
}

#[unsafe(no_mangle)]
pub extern "C" fn __eko_libm_sqrt(x: f64) -> f64 {
    crate::math::sqrt(x)
}
