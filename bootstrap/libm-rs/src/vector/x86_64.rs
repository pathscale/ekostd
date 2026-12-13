//! x86-64 vector math implementations under the x86-64 Vector Function ABI:
//! - SSE2 baseline (`_ZGVbN4v_*` for `f32`, `_ZGVbN2v_*` for `f64`)
//! - AVX2 (`_ZGVdN8v_*` for `f32`, `_ZGVdN4v_*` for `f64`), gated by `target_feature = "avx2"`
//! - AVX-512F (`_ZGVeN16v_*` for `f32`, `_ZGVeN8v_*` for `f64`), gated by `target_feature = "avx512f"`
//!
//! Algorithms are ported from ARM `optimized-routines` (MIT License) using
//! native `core::arch::x86_64` SIMD intrinsics, with cold scalar `libm`
//! fallbacks for special values (NaN, Inf, subnormals, overflow, underflow,
//! and non-positive inputs to `log`/`logf`).

#![allow(improper_ctypes_definitions)]

use core::arch::x86_64::*;
use core::mem::transmute;

// ---------------------------------------------------------------------------
// Shared polynomial constants (ARM optimized-routines, MIT License)
// ---------------------------------------------------------------------------

// expf constants (ported from ARM optimized-routines math/aarch64/advsimd/expf.c)
const EXPF_INV_LN2: f32 = 1.4426950408889634_f32;
const EXPF_LN2_HI: f32 = 0.693145751953125_f32;
const EXPF_LN2_LO: f32 = 1.428606765330187e-6_f32;
const EXPF_C0: f32 = 0.5_f32;
const EXPF_C1: f32 = 0.1666666716_f32;
const EXPF_C2: f32 = 0.0416666679_f32;
const EXPF_C3: f32 = 0.0083333338_f32;
const EXPF_C4: f32 = 0.0013888889_f32;
const EXPF_BOUND: f32 = 88.0_f32;

// logf constants (ported from ARM optimized-routines math/aarch64/advsimd/logf.c)
const LOGF_OFF: i32 = 0x3f2a_aaab_u32 as i32;
const LOGF_MANT_MASK: i32 = 0x007f_ffff_u32 as i32;
const LOGF_LN2: f32 = core::f32::consts::LN_2;
const LOGF_C1: f32 = -0.5000000000_f32;
const LOGF_C2: f32 = 0.3333333135_f32;
const LOGF_C3: f32 = -0.2499999851_f32;
const LOGF_C4: f32 = 0.2000047863_f32;
const LOGF_C5: f32 = -0.1666772962_f32;
const LOGF_C6: f32 = 0.1424234360_f32;
const LOGF_C7: f32 = -0.1235234886_f32;

// exp (f64) constants (ported from ARM optimized-routines math/aarch64/advsimd/exp.c)
const EXP_INV_LN2: f64 = 1.44269504088896340736_f64;
const EXP_SHIFT: f64 = 6755399441055744.0_f64; // 1.5 * 2^52
const EXP_LN2_HI: f64 = 0.69314718036912381649_f64;
const EXP_LN2_LO: f64 = 1.90821492927058770002e-10_f64;
const EXP_C2: f64 = 1.0 / 2.0;
const EXP_C3: f64 = 1.0 / 6.0;
const EXP_C4: f64 = 1.0 / 24.0;
const EXP_C5: f64 = 1.0 / 120.0;
const EXP_C6: f64 = 1.0 / 720.0;
const EXP_C7: f64 = 1.0 / 5040.0;
const EXP_C8: f64 = 1.0 / 40320.0;
const EXP_C9: f64 = 1.0 / 362880.0;
const EXP_C10: f64 = 1.0 / 3628800.0;
const EXP_C11: f64 = 1.0 / 39916800.0;
const EXP_BOUND: f64 = 708.0_f64;

// log (f64) constants (ported from ARM optimized-routines / SLEEF, MIT / BSL-1.0)
const LOG_MANT_MASK: i64 = 0x000f_ffff_ffff_ffff_u64 as i64;
const LOG_EXP_ONE: i64 = 0x3ff0_0000_0000_0000_u64 as i64;
const LOG_BIAS_2P52: i64 = 0x4330_0000_0000_0000_u64 as i64;
const LOG_BIAS_SUB: f64 = 4503599627371519.0_f64; // 2^52 + 1023
const LOG_SQRT2: f64 = core::f64::consts::SQRT_2;
const LOG_LN2: f64 = core::f64::consts::LN_2;
const LOG_P3: f64 = 1.0 / 3.0;
const LOG_P5: f64 = 1.0 / 5.0;
const LOG_P7: f64 = 1.0 / 7.0;
const LOG_P9: f64 = 1.0 / 9.0;
const LOG_P11: f64 = 1.0 / 11.0;
const LOG_P13: f64 = 1.0 / 13.0;
const LOG_P15: f64 = 1.0 / 15.0;
const LOG_P17: f64 = 1.0 / 17.0;

// ---------------------------------------------------------------------------
// Cold scalar fallbacks for special-value lanes
// ---------------------------------------------------------------------------

#[cold]
#[inline(never)]
unsafe fn fallback_expf_128(x: __m128) -> __m128 {
    let v: [f32; 4] = transmute(x);
    transmute([
        crate::math::expf(v[0]),
        crate::math::expf(v[1]),
        crate::math::expf(v[2]),
        crate::math::expf(v[3]),
    ])
}

#[cold]
#[inline(never)]
unsafe fn fallback_logf_128(x: __m128) -> __m128 {
    let v: [f32; 4] = transmute(x);
    transmute([
        crate::math::logf(v[0]),
        crate::math::logf(v[1]),
        crate::math::logf(v[2]),
        crate::math::logf(v[3]),
    ])
}

#[cold]
#[inline(never)]
unsafe fn fallback_exp_128(x: __m128d) -> __m128d {
    let v: [f64; 2] = transmute(x);
    transmute([crate::math::exp(v[0]), crate::math::exp(v[1])])
}

#[cold]
#[inline(never)]
unsafe fn fallback_log_128(x: __m128d) -> __m128d {
    let v: [f64; 2] = transmute(x);
    transmute([crate::math::log(v[0]), crate::math::log(v[1])])
}

// ---------------------------------------------------------------------------
// SSE2 baseline (`_ZGVbN4v_*` / `_ZGVbN2v_*`)
// ---------------------------------------------------------------------------

/// Vector `expf` (4x `f32`, SSE2).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/expf.c` (MIT License).
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVbN4v_expf(x: __m128) -> __m128 {
    unsafe {
        let abs_mask = _mm_castsi128_ps(_mm_set1_epi32(0x7fff_ffff_u32 as i32));
        let abs_x = _mm_and_ps(x, abs_mask);
        let in_range = _mm_cmplt_ps(abs_x, _mm_set1_ps(EXPF_BOUND));
        if _mm_movemask_ps(in_range) != 0xF {
            return fallback_expf_128(x);
        }

        let z = _mm_mul_ps(x, _mm_set1_ps(EXPF_INV_LN2));
        let n_i32 = _mm_cvtps_epi32(z);
        let n = _mm_cvtepi32_ps(n_i32);

        let r = _mm_sub_ps(x, _mm_mul_ps(n, _mm_set1_ps(EXPF_LN2_HI)));
        let r = _mm_sub_ps(r, _mm_mul_ps(n, _mm_set1_ps(EXPF_LN2_LO)));

        let r2 = _mm_mul_ps(r, r);
        let mut p = _mm_add_ps(_mm_mul_ps(_mm_set1_ps(EXPF_C4), r), _mm_set1_ps(EXPF_C3));
        p = _mm_add_ps(_mm_mul_ps(p, r), _mm_set1_ps(EXPF_C2));
        p = _mm_add_ps(_mm_mul_ps(p, r), _mm_set1_ps(EXPF_C1));
        p = _mm_add_ps(_mm_mul_ps(p, r), _mm_set1_ps(EXPF_C0));
        let poly = _mm_add_ps(_mm_add_ps(_mm_set1_ps(1.0), r), _mm_mul_ps(r2, p));

        let scale_bits = _mm_slli_epi32(_mm_add_epi32(n_i32, _mm_set1_epi32(127)), 23);
        let scale = _mm_castsi128_ps(scale_bits);
        _mm_mul_ps(poly, scale)
    }
}

/// Vector `logf` (4x `f32`, SSE2).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/logf.c` (MIT License).
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVbN4v_logf(x: __m128) -> __m128 {
    unsafe {
        let ge_min = _mm_cmpge_ps(x, _mm_set1_ps(f32::MIN_POSITIVE));
        let lt_inf = _mm_cmplt_ps(x, _mm_set1_ps(f32::INFINITY));
        if _mm_movemask_ps(_mm_and_ps(ge_min, lt_inf)) != 0xF {
            return fallback_logf_128(x);
        }

        let ix = _mm_castps_si128(x);
        let off = _mm_set1_epi32(LOGF_OFF);
        let u = _mm_sub_epi32(ix, off);
        let k = _mm_cvtepi32_ps(_mm_srai_epi32(u, 23));
        let m_bits = _mm_add_epi32(_mm_and_si128(u, _mm_set1_epi32(LOGF_MANT_MASK)), off);
        let m = _mm_castsi128_ps(m_bits);
        let r = _mm_sub_ps(m, _mm_set1_ps(1.0));
        let r2 = _mm_mul_ps(r, r);

        let mut p = _mm_add_ps(_mm_mul_ps(_mm_set1_ps(LOGF_C7), r), _mm_set1_ps(LOGF_C6));
        p = _mm_add_ps(_mm_mul_ps(p, r), _mm_set1_ps(LOGF_C5));
        p = _mm_add_ps(_mm_mul_ps(p, r), _mm_set1_ps(LOGF_C4));
        p = _mm_add_ps(_mm_mul_ps(p, r), _mm_set1_ps(LOGF_C3));
        p = _mm_add_ps(_mm_mul_ps(p, r), _mm_set1_ps(LOGF_C2));
        p = _mm_add_ps(_mm_mul_ps(p, r), _mm_set1_ps(LOGF_C1));
        let poly = _mm_add_ps(r, _mm_mul_ps(r2, p));

        _mm_add_ps(_mm_mul_ps(k, _mm_set1_ps(LOGF_LN2)), poly)
    }
}

/// Vector `exp` (2x `f64`, SSE2).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/exp.c` (MIT License).
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVbN2v_exp(x: __m128d) -> __m128d {
    unsafe {
        let abs_mask = _mm_castsi128_pd(_mm_set1_epi64x(0x7fff_ffff_ffff_ffff_u64 as i64));
        let abs_x = _mm_and_pd(x, abs_mask);
        let in_range = _mm_cmplt_pd(abs_x, _mm_set1_pd(EXP_BOUND));
        if _mm_movemask_pd(in_range) != 0x3 {
            return fallback_exp_128(x);
        }

        let shift = _mm_set1_pd(EXP_SHIFT);
        let z = _mm_add_pd(_mm_mul_pd(x, _mm_set1_pd(EXP_INV_LN2)), shift);
        let n = _mm_sub_pd(z, shift);

        let r = _mm_sub_pd(x, _mm_mul_pd(n, _mm_set1_pd(EXP_LN2_HI)));
        let r = _mm_sub_pd(r, _mm_mul_pd(n, _mm_set1_pd(EXP_LN2_LO)));
        let r2 = _mm_mul_pd(r, r);

        let mut p = _mm_add_pd(_mm_mul_pd(_mm_set1_pd(EXP_C11), r), _mm_set1_pd(EXP_C10));
        p = _mm_add_pd(_mm_mul_pd(p, r), _mm_set1_pd(EXP_C9));
        p = _mm_add_pd(_mm_mul_pd(p, r), _mm_set1_pd(EXP_C8));
        p = _mm_add_pd(_mm_mul_pd(p, r), _mm_set1_pd(EXP_C7));
        p = _mm_add_pd(_mm_mul_pd(p, r), _mm_set1_pd(EXP_C6));
        p = _mm_add_pd(_mm_mul_pd(p, r), _mm_set1_pd(EXP_C5));
        p = _mm_add_pd(_mm_mul_pd(p, r), _mm_set1_pd(EXP_C4));
        p = _mm_add_pd(_mm_mul_pd(p, r), _mm_set1_pd(EXP_C3));
        p = _mm_add_pd(_mm_mul_pd(p, r), _mm_set1_pd(EXP_C2));
        let poly = _mm_add_pd(_mm_add_pd(_mm_set1_pd(1.0), r), _mm_mul_pd(r2, p));

        let scale_bits = _mm_slli_epi64(
            _mm_add_epi64(_mm_castpd_si128(z), _mm_set1_epi64x(1023)),
            52,
        );
        let scale = _mm_castsi128_pd(scale_bits);
        _mm_mul_pd(poly, scale)
    }
}

/// Vector `log` (2x `f64`, SSE2).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/log.c` / SLEEF (MIT / BSL-1.0).
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVbN2v_log(x: __m128d) -> __m128d {
    unsafe {
        let ge_min = _mm_cmpge_pd(x, _mm_set1_pd(f64::MIN_POSITIVE));
        let lt_inf = _mm_cmplt_pd(x, _mm_set1_pd(f64::INFINITY));
        if _mm_movemask_pd(_mm_and_pd(ge_min, lt_inf)) != 0x3 {
            return fallback_log_128(x);
        }

        let ix = _mm_castpd_si128(x);
        let e_bits = _mm_srli_epi64(ix, 52);
        let e_f64 = _mm_sub_pd(
            _mm_castsi128_pd(_mm_or_si128(e_bits, _mm_set1_epi64x(LOG_BIAS_2P52))),
            _mm_set1_pd(LOG_BIAS_SUB),
        );

        let m_bits = _mm_or_si128(
            _mm_and_si128(ix, _mm_set1_epi64x(LOG_MANT_MASK)),
            _mm_set1_epi64x(LOG_EXP_ONE),
        );
        let m_raw = _mm_castsi128_pd(m_bits);
        let gt_sqrt2 = _mm_cmpgt_pd(m_raw, _mm_set1_pd(LOG_SQRT2));
        let m = _mm_or_pd(
            _mm_and_pd(gt_sqrt2, _mm_mul_pd(m_raw, _mm_set1_pd(0.5))),
            _mm_andnot_pd(gt_sqrt2, m_raw),
        );
        let k = _mm_add_pd(e_f64, _mm_and_pd(gt_sqrt2, _mm_set1_pd(1.0)));

        let one = _mm_set1_pd(1.0);
        let s = _mm_div_pd(_mm_sub_pd(m, one), _mm_add_pd(m, one));
        let s2 = _mm_mul_pd(s, s);

        let mut p = _mm_add_pd(_mm_mul_pd(_mm_set1_pd(LOG_P17), s2), _mm_set1_pd(LOG_P15));
        p = _mm_add_pd(_mm_mul_pd(p, s2), _mm_set1_pd(LOG_P13));
        p = _mm_add_pd(_mm_mul_pd(p, s2), _mm_set1_pd(LOG_P11));
        p = _mm_add_pd(_mm_mul_pd(p, s2), _mm_set1_pd(LOG_P9));
        p = _mm_add_pd(_mm_mul_pd(p, s2), _mm_set1_pd(LOG_P7));
        p = _mm_add_pd(_mm_mul_pd(p, s2), _mm_set1_pd(LOG_P5));
        p = _mm_add_pd(_mm_mul_pd(p, s2), _mm_set1_pd(LOG_P3));

        let log_m = _mm_mul_pd(_mm_set1_pd(2.0), _mm_add_pd(s, _mm_mul_pd(_mm_mul_pd(s, s2), p)));
        _mm_add_pd(_mm_mul_pd(k, _mm_set1_pd(LOG_LN2)), log_m)
    }
}

// Re-exports used by `slice_fn!` in `src/vector.rs`.
pub use _ZGVbN2v_exp as exp2l;
pub use _ZGVbN2v_log as log2l;
pub use _ZGVbN4v_expf as expf4l;
pub use _ZGVbN4v_logf as logf4l;
pub type F64x2 = __m128d;
pub type F32x4 = __m128;

// ---------------------------------------------------------------------------
// AVX2 (`_ZGVdN8v_*` / `_ZGVdN4v_*`), gated by `target_feature = "avx2"`
// ---------------------------------------------------------------------------

#[cfg(target_feature = "avx2")]
#[cold]
#[inline(never)]
unsafe fn fallback_expf_256(x: __m256) -> __m256 {
    let v: [f32; 8] = transmute(x);
    transmute([
        crate::math::expf(v[0]),
        crate::math::expf(v[1]),
        crate::math::expf(v[2]),
        crate::math::expf(v[3]),
        crate::math::expf(v[4]),
        crate::math::expf(v[5]),
        crate::math::expf(v[6]),
        crate::math::expf(v[7]),
    ])
}

#[cfg(target_feature = "avx2")]
#[cold]
#[inline(never)]
unsafe fn fallback_logf_256(x: __m256) -> __m256 {
    let v: [f32; 8] = transmute(x);
    transmute([
        crate::math::logf(v[0]),
        crate::math::logf(v[1]),
        crate::math::logf(v[2]),
        crate::math::logf(v[3]),
        crate::math::logf(v[4]),
        crate::math::logf(v[5]),
        crate::math::logf(v[6]),
        crate::math::logf(v[7]),
    ])
}

#[cfg(target_feature = "avx2")]
#[cold]
#[inline(never)]
unsafe fn fallback_exp_256(x: __m256d) -> __m256d {
    let v: [f64; 4] = transmute(x);
    transmute([
        crate::math::exp(v[0]),
        crate::math::exp(v[1]),
        crate::math::exp(v[2]),
        crate::math::exp(v[3]),
    ])
}

#[cfg(target_feature = "avx2")]
#[cold]
#[inline(never)]
unsafe fn fallback_log_256(x: __m256d) -> __m256d {
    let v: [f64; 4] = transmute(x);
    transmute([
        crate::math::log(v[0]),
        crate::math::log(v[1]),
        crate::math::log(v[2]),
        crate::math::log(v[3]),
    ])
}

/// Vector `expf` (8x `f32`, AVX2).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/expf.c` (MIT License).
#[cfg(target_feature = "avx2")]
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVdN8v_expf(x: __m256) -> __m256 {
    unsafe {
        let abs_mask = _mm256_castsi256_ps(_mm256_set1_epi32(0x7fff_ffff_u32 as i32));
        let abs_x = _mm256_and_ps(x, abs_mask);
        let in_range = _mm256_cmp_ps(abs_x, _mm256_set1_ps(EXPF_BOUND), _CMP_LT_OQ);
        if _mm256_movemask_ps(in_range) != 0xFF {
            return fallback_expf_256(x);
        }

        let z = _mm256_mul_ps(x, _mm256_set1_ps(EXPF_INV_LN2));
        let n_i32 = _mm256_cvtps_epi32(z);
        let n = _mm256_cvtepi32_ps(n_i32);

        let r = _mm256_sub_ps(x, _mm256_mul_ps(n, _mm256_set1_ps(EXPF_LN2_HI)));
        let r = _mm256_sub_ps(r, _mm256_mul_ps(n, _mm256_set1_ps(EXPF_LN2_LO)));

        let r2 = _mm256_mul_ps(r, r);
        let mut p = _mm256_add_ps(_mm256_mul_ps(_mm256_set1_ps(EXPF_C4), r), _mm256_set1_ps(EXPF_C3));
        p = _mm256_add_ps(_mm256_mul_ps(p, r), _mm256_set1_ps(EXPF_C2));
        p = _mm256_add_ps(_mm256_mul_ps(p, r), _mm256_set1_ps(EXPF_C1));
        p = _mm256_add_ps(_mm256_mul_ps(p, r), _mm256_set1_ps(EXPF_C0));
        let poly = _mm256_add_ps(_mm256_add_ps(_mm256_set1_ps(1.0), r), _mm256_mul_ps(r2, p));

        let scale_bits = _mm256_slli_epi32(_mm256_add_epi32(n_i32, _mm256_set1_epi32(127)), 23);
        let scale = _mm256_castsi256_ps(scale_bits);
        _mm256_mul_ps(poly, scale)
    }
}

/// Vector `logf` (8x `f32`, AVX2).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/logf.c` (MIT License).
#[cfg(target_feature = "avx2")]
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVdN8v_logf(x: __m256) -> __m256 {
    unsafe {
        let ge_min = _mm256_cmp_ps(x, _mm256_set1_ps(f32::MIN_POSITIVE), _CMP_GE_OQ);
        let lt_inf = _mm256_cmp_ps(x, _mm256_set1_ps(f32::INFINITY), _CMP_LT_OQ);
        if _mm256_movemask_ps(_mm256_and_ps(ge_min, lt_inf)) != 0xFF {
            return fallback_logf_256(x);
        }

        let ix = _mm256_castps_si256(x);
        let off = _mm256_set1_epi32(LOGF_OFF);
        let u = _mm256_sub_epi32(ix, off);
        let k = _mm256_cvtepi32_ps(_mm256_srai_epi32(u, 23));
        let m_bits = _mm256_add_epi32(_mm256_and_si256(u, _mm256_set1_epi32(LOGF_MANT_MASK)), off);
        let m = _mm256_castsi256_ps(m_bits);
        let r = _mm256_sub_ps(m, _mm256_set1_ps(1.0));
        let r2 = _mm256_mul_ps(r, r);

        let mut p = _mm256_add_ps(_mm256_mul_ps(_mm256_set1_ps(LOGF_C7), r), _mm256_set1_ps(LOGF_C6));
        p = _mm256_add_ps(_mm256_mul_ps(p, r), _mm256_set1_ps(LOGF_C5));
        p = _mm256_add_ps(_mm256_mul_ps(p, r), _mm256_set1_ps(LOGF_C4));
        p = _mm256_add_ps(_mm256_mul_ps(p, r), _mm256_set1_ps(LOGF_C3));
        p = _mm256_add_ps(_mm256_mul_ps(p, r), _mm256_set1_ps(LOGF_C2));
        p = _mm256_add_ps(_mm256_mul_ps(p, r), _mm256_set1_ps(LOGF_C1));
        let poly = _mm256_add_ps(r, _mm256_mul_ps(r2, p));

        _mm256_add_ps(_mm256_mul_ps(k, _mm256_set1_ps(LOGF_LN2)), poly)
    }
}

/// Vector `exp` (4x `f64`, AVX2).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/exp.c` (MIT License).
#[cfg(target_feature = "avx2")]
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVdN4v_exp(x: __m256d) -> __m256d {
    unsafe {
        let abs_mask = _mm256_castsi256_pd(_mm256_set1_epi64x(0x7fff_ffff_ffff_ffff_u64 as i64));
        let abs_x = _mm256_and_pd(x, abs_mask);
        let in_range = _mm256_cmp_pd(abs_x, _mm256_set1_pd(EXP_BOUND), _CMP_LT_OQ);
        if _mm256_movemask_pd(in_range) != 0xF {
            return fallback_exp_256(x);
        }

        let shift = _mm256_set1_pd(EXP_SHIFT);
        let z = _mm256_add_pd(_mm256_mul_pd(x, _mm256_set1_pd(EXP_INV_LN2)), shift);
        let n = _mm256_sub_pd(z, shift);

        let r = _mm256_sub_pd(x, _mm256_mul_pd(n, _mm256_set1_pd(EXP_LN2_HI)));
        let r = _mm256_sub_pd(r, _mm256_mul_pd(n, _mm256_set1_pd(EXP_LN2_LO)));
        let r2 = _mm256_mul_pd(r, r);

        let mut p = _mm256_add_pd(_mm256_mul_pd(_mm256_set1_pd(EXP_C11), r), _mm256_set1_pd(EXP_C10));
        p = _mm256_add_pd(_mm256_mul_pd(p, r), _mm256_set1_pd(EXP_C9));
        p = _mm256_add_pd(_mm256_mul_pd(p, r), _mm256_set1_pd(EXP_C8));
        p = _mm256_add_pd(_mm256_mul_pd(p, r), _mm256_set1_pd(EXP_C7));
        p = _mm256_add_pd(_mm256_mul_pd(p, r), _mm256_set1_pd(EXP_C6));
        p = _mm256_add_pd(_mm256_mul_pd(p, r), _mm256_set1_pd(EXP_C5));
        p = _mm256_add_pd(_mm256_mul_pd(p, r), _mm256_set1_pd(EXP_C4));
        p = _mm256_add_pd(_mm256_mul_pd(p, r), _mm256_set1_pd(EXP_C3));
        p = _mm256_add_pd(_mm256_mul_pd(p, r), _mm256_set1_pd(EXP_C2));
        let poly = _mm256_add_pd(_mm256_add_pd(_mm256_set1_pd(1.0), r), _mm256_mul_pd(r2, p));

        let scale_bits = _mm256_slli_epi64(
            _mm256_add_epi64(_mm256_castpd_si256(z), _mm256_set1_epi64x(1023)),
            52,
        );
        let scale = _mm256_castsi256_pd(scale_bits);
        _mm256_mul_pd(poly, scale)
    }
}

/// Vector `log` (4x `f64`, AVX2).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/log.c` / SLEEF (MIT / BSL-1.0).
#[cfg(target_feature = "avx2")]
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVdN4v_log(x: __m256d) -> __m256d {
    unsafe {
        let ge_min = _mm256_cmp_pd(x, _mm256_set1_pd(f64::MIN_POSITIVE), _CMP_GE_OQ);
        let lt_inf = _mm256_cmp_pd(x, _mm256_set1_pd(f64::INFINITY), _CMP_LT_OQ);
        if _mm256_movemask_pd(_mm256_and_pd(ge_min, lt_inf)) != 0xF {
            return fallback_log_256(x);
        }

        let ix = _mm256_castpd_si256(x);
        let e_bits = _mm256_srli_epi64(ix, 52);
        let e_f64 = _mm256_sub_pd(
            _mm256_castsi256_pd(_mm256_or_si256(e_bits, _mm256_set1_epi64x(LOG_BIAS_2P52))),
            _mm256_set1_pd(LOG_BIAS_SUB),
        );

        let m_bits = _mm256_or_si256(
            _mm256_and_si256(ix, _mm256_set1_epi64x(LOG_MANT_MASK)),
            _mm256_set1_epi64x(LOG_EXP_ONE),
        );
        let m_raw = _mm256_castsi256_pd(m_bits);
        let gt_sqrt2 = _mm256_cmp_pd(m_raw, _mm256_set1_pd(LOG_SQRT2), _CMP_GT_OQ);
        let m = _mm256_blendv_pd(m_raw, _mm256_mul_pd(m_raw, _mm256_set1_pd(0.5)), gt_sqrt2);
        let k = _mm256_add_pd(e_f64, _mm256_and_pd(gt_sqrt2, _mm256_set1_pd(1.0)));

        let one = _mm256_set1_pd(1.0);
        let s = _mm256_div_pd(_mm256_sub_pd(m, one), _mm256_add_pd(m, one));
        let s2 = _mm256_mul_pd(s, s);

        let mut p = _mm256_add_pd(_mm256_mul_pd(_mm256_set1_pd(LOG_P17), s2), _mm256_set1_pd(LOG_P15));
        p = _mm256_add_pd(_mm256_mul_pd(p, s2), _mm256_set1_pd(LOG_P13));
        p = _mm256_add_pd(_mm256_mul_pd(p, s2), _mm256_set1_pd(LOG_P11));
        p = _mm256_add_pd(_mm256_mul_pd(p, s2), _mm256_set1_pd(LOG_P9));
        p = _mm256_add_pd(_mm256_mul_pd(p, s2), _mm256_set1_pd(LOG_P7));
        p = _mm256_add_pd(_mm256_mul_pd(p, s2), _mm256_set1_pd(LOG_P5));
        p = _mm256_add_pd(_mm256_mul_pd(p, s2), _mm256_set1_pd(LOG_P3));

        let log_m = _mm256_mul_pd(
            _mm256_set1_pd(2.0),
            _mm256_add_pd(s, _mm256_mul_pd(_mm256_mul_pd(s, s2), p)),
        );
        _mm256_add_pd(_mm256_mul_pd(k, _mm256_set1_pd(LOG_LN2)), log_m)
    }
}

// ---------------------------------------------------------------------------
// AVX-512F (`_ZGVeN16v_*` / `_ZGVeN8v_*`), gated by `target_feature = "avx512f"`
// ---------------------------------------------------------------------------

#[cfg(target_feature = "avx512f")]
#[cold]
#[inline(never)]
unsafe fn fallback_expf_512(x: __m512) -> __m512 {
    let v: [f32; 16] = transmute(x);
    let mut out = [0.0_f32; 16];
    let mut i = 0;
    while i < 16 {
        out[i] = crate::math::expf(v[i]);
        i += 1;
    }
    transmute(out)
}

#[cfg(target_feature = "avx512f")]
#[cold]
#[inline(never)]
unsafe fn fallback_logf_512(x: __m512) -> __m512 {
    let v: [f32; 16] = transmute(x);
    let mut out = [0.0_f32; 16];
    let mut i = 0;
    while i < 16 {
        out[i] = crate::math::logf(v[i]);
        i += 1;
    }
    transmute(out)
}

#[cfg(target_feature = "avx512f")]
#[cold]
#[inline(never)]
unsafe fn fallback_exp_512(x: __m512d) -> __m512d {
    let v: [f64; 8] = transmute(x);
    let mut out = [0.0_f64; 8];
    let mut i = 0;
    while i < 8 {
        out[i] = crate::math::exp(v[i]);
        i += 1;
    }
    transmute(out)
}

#[cfg(target_feature = "avx512f")]
#[cold]
#[inline(never)]
unsafe fn fallback_log_512(x: __m512d) -> __m512d {
    let v: [f64; 8] = transmute(x);
    let mut out = [0.0_f64; 8];
    let mut i = 0;
    while i < 8 {
        out[i] = crate::math::log(v[i]);
        i += 1;
    }
    transmute(out)
}

/// Vector `expf` (16x `f32`, AVX-512F).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/expf.c` (MIT License).
#[cfg(target_feature = "avx512f")]
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVeN16v_expf(x: __m512) -> __m512 {
    unsafe {
        let abs_x = _mm512_castsi512_ps(_mm512_and_si512(
            _mm512_castps_si512(x),
            _mm512_set1_epi32(0x7fff_ffff_u32 as i32),
        ));
        let in_range: __mmask16 = _mm512_cmp_ps_mask(abs_x, _mm512_set1_ps(EXPF_BOUND), _CMP_LT_OQ);
        if in_range != 0xFFFF {
            return fallback_expf_512(x);
        }

        let z = _mm512_mul_ps(x, _mm512_set1_ps(EXPF_INV_LN2));
        let n_i32 = _mm512_cvtps_epi32(z);
        let n = _mm512_cvtepi32_ps(n_i32);

        let r = _mm512_sub_ps(x, _mm512_mul_ps(n, _mm512_set1_ps(EXPF_LN2_HI)));
        let r = _mm512_sub_ps(r, _mm512_mul_ps(n, _mm512_set1_ps(EXPF_LN2_LO)));

        let r2 = _mm512_mul_ps(r, r);
        let mut p = _mm512_fmadd_ps(_mm512_set1_ps(EXPF_C4), r, _mm512_set1_ps(EXPF_C3));
        p = _mm512_fmadd_ps(p, r, _mm512_set1_ps(EXPF_C2));
        p = _mm512_fmadd_ps(p, r, _mm512_set1_ps(EXPF_C1));
        p = _mm512_fmadd_ps(p, r, _mm512_set1_ps(EXPF_C0));
        let poly = _mm512_fmadd_ps(r2, p, _mm512_add_ps(_mm512_set1_ps(1.0), r));

        let scale_bits = _mm512_slli_epi32(_mm512_add_epi32(n_i32, _mm512_set1_epi32(127)), 23);
        let scale = _mm512_castsi512_ps(scale_bits);
        _mm512_mul_ps(poly, scale)
    }
}

/// Vector `logf` (16x `f32`, AVX-512F).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/logf.c` (MIT License).
#[cfg(target_feature = "avx512f")]
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVeN16v_logf(x: __m512) -> __m512 {
    unsafe {
        let ge_min: __mmask16 = _mm512_cmp_ps_mask(x, _mm512_set1_ps(f32::MIN_POSITIVE), _CMP_GE_OQ);
        let lt_inf: __mmask16 = _mm512_cmp_ps_mask(x, _mm512_set1_ps(f32::INFINITY), _CMP_LT_OQ);
        if (ge_min & lt_inf) != 0xFFFF {
            return fallback_logf_512(x);
        }

        let ix = _mm512_castps_si512(x);
        let off = _mm512_set1_epi32(LOGF_OFF);
        let u = _mm512_sub_epi32(ix, off);
        let k = _mm512_cvtepi32_ps(_mm512_srai_epi32(u, 23));
        let m_bits = _mm512_add_epi32(_mm512_and_si512(u, _mm512_set1_epi32(LOGF_MANT_MASK)), off);
        let m = _mm512_castsi512_ps(m_bits);
        let r = _mm512_sub_ps(m, _mm512_set1_ps(1.0));
        let r2 = _mm512_mul_ps(r, r);

        let mut p = _mm512_fmadd_ps(_mm512_set1_ps(LOGF_C7), r, _mm512_set1_ps(LOGF_C6));
        p = _mm512_fmadd_ps(p, r, _mm512_set1_ps(LOGF_C5));
        p = _mm512_fmadd_ps(p, r, _mm512_set1_ps(LOGF_C4));
        p = _mm512_fmadd_ps(p, r, _mm512_set1_ps(LOGF_C3));
        p = _mm512_fmadd_ps(p, r, _mm512_set1_ps(LOGF_C2));
        p = _mm512_fmadd_ps(p, r, _mm512_set1_ps(LOGF_C1));
        let poly = _mm512_fmadd_ps(r2, p, r);

        _mm512_fmadd_ps(k, _mm512_set1_ps(LOGF_LN2), poly)
    }
}

/// Vector `exp` (8x `f64`, AVX-512F).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/exp.c` (MIT License).
#[cfg(target_feature = "avx512f")]
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVeN8v_exp(x: __m512d) -> __m512d {
    unsafe {
        let abs_x = _mm512_castsi512_pd(_mm512_and_si512(
            _mm512_castpd_si512(x),
            _mm512_set1_epi64(0x7fff_ffff_ffff_ffff_u64 as i64),
        ));
        let in_range: __mmask8 = _mm512_cmp_pd_mask(abs_x, _mm512_set1_pd(EXP_BOUND), _CMP_LT_OQ);
        if in_range != 0xFF {
            return fallback_exp_512(x);
        }

        let shift = _mm512_set1_pd(EXP_SHIFT);
        let z = _mm512_fmadd_pd(x, _mm512_set1_pd(EXP_INV_LN2), shift);
        let n = _mm512_sub_pd(z, shift);

        let r = _mm512_sub_pd(x, _mm512_mul_pd(n, _mm512_set1_pd(EXP_LN2_HI)));
        let r = _mm512_sub_pd(r, _mm512_mul_pd(n, _mm512_set1_pd(EXP_LN2_LO)));
        let r2 = _mm512_mul_pd(r, r);

        let mut p = _mm512_fmadd_pd(_mm512_set1_pd(EXP_C11), r, _mm512_set1_pd(EXP_C10));
        p = _mm512_fmadd_pd(p, r, _mm512_set1_pd(EXP_C9));
        p = _mm512_fmadd_pd(p, r, _mm512_set1_pd(EXP_C8));
        p = _mm512_fmadd_pd(p, r, _mm512_set1_pd(EXP_C7));
        p = _mm512_fmadd_pd(p, r, _mm512_set1_pd(EXP_C6));
        p = _mm512_fmadd_pd(p, r, _mm512_set1_pd(EXP_C5));
        p = _mm512_fmadd_pd(p, r, _mm512_set1_pd(EXP_C4));
        p = _mm512_fmadd_pd(p, r, _mm512_set1_pd(EXP_C3));
        p = _mm512_fmadd_pd(p, r, _mm512_set1_pd(EXP_C2));
        let poly = _mm512_fmadd_pd(r2, p, _mm512_add_pd(_mm512_set1_pd(1.0), r));

        let scale_bits = _mm512_slli_epi64(
            _mm512_add_epi64(_mm512_castpd_si512(z), _mm512_set1_epi64(1023)),
            52,
        );
        let scale = _mm512_castsi512_pd(scale_bits);
        _mm512_mul_pd(poly, scale)
    }
}

/// Vector `log` (8x `f64`, AVX-512F).
/// Ported from ARM `optimized-routines` `math/aarch64/advsimd/log.c` / SLEEF (MIT / BSL-1.0).
#[cfg(target_feature = "avx512f")]
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVeN8v_log(x: __m512d) -> __m512d {
    unsafe {
        let ge_min: __mmask8 = _mm512_cmp_pd_mask(x, _mm512_set1_pd(f64::MIN_POSITIVE), _CMP_GE_OQ);
        let lt_inf: __mmask8 = _mm512_cmp_pd_mask(x, _mm512_set1_pd(f64::INFINITY), _CMP_LT_OQ);
        if (ge_min & lt_inf) != 0xFF {
            return fallback_log_512(x);
        }

        let ix = _mm512_castpd_si512(x);
        let e_bits = _mm512_srli_epi64(ix, 52);
        let e_f64 = _mm512_sub_pd(
            _mm512_castsi512_pd(_mm512_or_si512(e_bits, _mm512_set1_epi64(LOG_BIAS_2P52))),
            _mm512_set1_pd(LOG_BIAS_SUB),
        );

        let m_bits = _mm512_or_si512(
            _mm512_and_si512(ix, _mm512_set1_epi64(LOG_MANT_MASK)),
            _mm512_set1_epi64(LOG_EXP_ONE),
        );
        let m_raw = _mm512_castsi512_pd(m_bits);
        let gt_sqrt2: __mmask8 = _mm512_cmp_pd_mask(m_raw, _mm512_set1_pd(LOG_SQRT2), _CMP_GT_OQ);
        let m = _mm512_mask_blend_pd(gt_sqrt2, m_raw, _mm512_mul_pd(m_raw, _mm512_set1_pd(0.5)));
        let k = _mm512_mask_add_pd(e_f64, gt_sqrt2, e_f64, _mm512_set1_pd(1.0));

        let one = _mm512_set1_pd(1.0);
        let s = _mm512_div_pd(_mm512_sub_pd(m, one), _mm512_add_pd(m, one));
        let s2 = _mm512_mul_pd(s, s);

        let mut p = _mm512_fmadd_pd(_mm512_set1_pd(LOG_P17), s2, _mm512_set1_pd(LOG_P15));
        p = _mm512_fmadd_pd(p, s2, _mm512_set1_pd(LOG_P13));
        p = _mm512_fmadd_pd(p, s2, _mm512_set1_pd(LOG_P11));
        p = _mm512_fmadd_pd(p, s2, _mm512_set1_pd(LOG_P9));
        p = _mm512_fmadd_pd(p, s2, _mm512_set1_pd(LOG_P7));
        p = _mm512_fmadd_pd(p, s2, _mm512_set1_pd(LOG_P5));
        p = _mm512_fmadd_pd(p, s2, _mm512_set1_pd(LOG_P3));

        let log_m = _mm512_mul_pd(
            _mm512_set1_pd(2.0),
            _mm512_fmadd_pd(_mm512_mul_pd(s, s2), p, s),
        );
        _mm512_fmadd_pd(k, _mm512_set1_pd(LOG_LN2), log_m)
    }
}
