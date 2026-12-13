//! aarch64 Advanced SIMD (NEON) vector math implementations (`_ZGVnN4v_*` and `_ZGVnN2v_*`).
//!
//! Algorithms are ported from ARM `optimized-routines` (MIT OR Apache-2.0 WITH LLVM-exception).
//! Each function cites its corresponding `optimized-routines` source file.
//! Fast paths use `core::arch::aarch64` AdvSIMD intrinsics; out-of-range and special IEEE-754
//! lanes (`NaN`, `+/-Inf`, `+/-0.0`, subnormals, overflow/underflow) delegate to `libm`.

#![allow(improper_ctypes_definitions)]

use core::arch::aarch64::*;
use core::mem::transmute;

pub type F64x2 = float64x2_t;
pub type F32x4 = float32x4_t;

#[cold]
#[inline(never)]
unsafe fn special_case_f32(
    x: float32x4_t,
    y: float32x4_t,
    mask: uint32x4_t,
    f: fn(f32) -> f32,
) -> float32x4_t {
    let xv: [f32; 4] = transmute(x);
    let mut yv: [f32; 4] = transmute(y);
    let mv: [u32; 4] = transmute(mask);
    let mut i = 0;
    while i < 4 {
        if mv[i] != 0 {
            yv[i] = f(xv[i]);
        }
        i += 1;
    }
    transmute(yv)
}

#[cold]
#[inline(never)]
unsafe fn special_case_f64(
    x: float64x2_t,
    y: float64x2_t,
    mask: uint64x2_t,
    f: fn(f64) -> f64,
) -> float64x2_t {
    let xv: [f64; 2] = transmute(x);
    let mut yv: [f64; 2] = transmute(y);
    let mv: [u64; 2] = transmute(mask);
    if mv[0] != 0 {
        yv[0] = f(xv[0]);
    }
    if mv[1] != 0 {
        yv[1] = f(xv[1]);
    }
    transmute(yv)
}

#[inline(always)]
unsafe fn any_u32(mask: uint32x4_t) -> bool {
    vmaxvq_u32(mask) != 0
}

#[inline(always)]
unsafe fn any_u64(mask: uint64x2_t) -> bool {
    vmaxvq_u32(vreinterpretq_u32_u64(mask)) != 0
}

#[inline(always)]
unsafe fn expm1_f32_inline(x: float32x4_t) -> float32x4_t {
    let inv_ln2 = vdupq_n_f32(1.4426950408889634_f32);
    let ln2_hi = vdupq_n_f32(0.693145751953125_f32);
    let ln2_lo = vdupq_n_f32(1.428606765330187e-6_f32);

    let n = vrndnq_f32(vmulq_f32(x, inv_ln2));
    let r = vfmsq_f32(vfmsq_f32(x, n, ln2_hi), n, ln2_lo);

    let e = vshlq_n_u32::<23>(vreinterpretq_u32_s32(vcvtq_s32_f32(n)));
    let scale = vreinterpretq_f32_u32(vaddq_u32(e, vdupq_n_u32(0x3f80_0000)));

    let c2 = vdupq_n_f32(0.5_f32);
    let c3 = vdupq_n_f32(0.1666666716337204_f32);
    let c4 = vdupq_n_f32(0.0416666679084301_f32);
    let c5 = vdupq_n_f32(0.008333333767950535_f32);
    let c6 = vdupq_n_f32(0.0013888889225199819_f32);
    let c7 = vdupq_n_f32(0.00019841270113829523_f32);

    let r2 = vmulq_f32(r, r);
    let p = vfmaq_f32(c6, c7, r);
    let p = vfmaq_f32(c5, p, r);
    let p = vfmaq_f32(c4, p, r);
    let p = vfmaq_f32(c3, p, r);
    let p = vfmaq_f32(c2, p, r);
    let poly = vfmaq_f32(r, p, r2);

    vfmaq_f32(vsubq_f32(scale, vdupq_n_f32(1.0)), poly, scale)
}

#[inline(always)]
unsafe fn expm1_f64_inline(x: float64x2_t) -> float64x2_t {
    let inv_ln2 = vdupq_n_f64(1.44269504088896340736_f64);
    let ln2_hi = vdupq_n_f64(6.93147180369123816490e-1_f64);
    let ln2_lo = vdupq_n_f64(1.90821492927058770002e-10_f64);

    let n = vrndnq_f64(vmulq_f64(x, inv_ln2));
    let r = vfmsq_f64(vfmsq_f64(x, n, ln2_hi), n, ln2_lo);

    let e = vshlq_n_u64::<52>(vreinterpretq_u64_s64(vcvtq_s64_f64(n)));
    let scale = vreinterpretq_f64_u64(vaddq_u64(e, vdupq_n_u64(0x3ff0_0000_0000_0000)));

    let c2 = vdupq_n_f64(0.5_f64);
    let c3 = vdupq_n_f64(1.66666666666666657415e-1_f64);
    let c4 = vdupq_n_f64(4.16666666666666643537e-2_f64);
    let c5 = vdupq_n_f64(8.33333333333333321769e-3_f64);
    let c6 = vdupq_n_f64(1.38888888888888894190e-3_f64);
    let c7 = vdupq_n_f64(1.98412698412698412529e-4_f64);
    let c8 = vdupq_n_f64(2.48015873015873015661e-5_f64);
    let c9 = vdupq_n_f64(2.75573192239858925106e-6_f64);
    let c10 = vdupq_n_f64(2.75573192239858882749e-7_f64);
    let c11 = vdupq_n_f64(2.50521083854417202251e-8_f64);
    let c12 = vdupq_n_f64(2.08767569878681001867e-9_f64);
    let c13 = vdupq_n_f64(1.60590438368216133410e-10_f64);
    let c14 = vdupq_n_f64(1.14707455977297245379e-11_f64);

    let r2 = vmulq_f64(r, r);
    let p = vfmaq_f64(c13, c14, r);
    let p = vfmaq_f64(c12, p, r);
    let p = vfmaq_f64(c11, p, r);
    let p = vfmaq_f64(c10, p, r);
    let p = vfmaq_f64(c9, p, r);
    let p = vfmaq_f64(c8, p, r);
    let p = vfmaq_f64(c7, p, r);
    let p = vfmaq_f64(c6, p, r);
    let p = vfmaq_f64(c5, p, r);
    let p = vfmaq_f64(c4, p, r);
    let p = vfmaq_f64(c3, p, r);
    let p = vfmaq_f64(c2, p, r);
    let poly = vfmaq_f64(r, p, r2);

    vfmaq_f64(vsubq_f64(scale, vdupq_n_f64(1.0)), poly, scale)
}

/// Vector `expf` (4x f32).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/expf.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN4v_expf(x: float32x4_t) -> float32x4_t {
    unsafe {
        let u = vreinterpretq_u32_f32(x);
        let cmp = vcgeq_u32(
            vandq_u32(u, vdupq_n_u32(0x7fff_ffff)),
            vdupq_n_u32(0x42ae_ac50),
        );

        let inv_ln2 = vdupq_n_f32(1.4426950408889634_f32);
        let ln2_hi = vdupq_n_f32(0.693145751953125_f32);
        let ln2_lo = vdupq_n_f32(1.428606765330187e-6_f32);

        let n = vrndnq_f32(vmulq_f32(x, inv_ln2));
        let r = vfmsq_f32(vfmsq_f32(x, n, ln2_hi), n, ln2_lo);

        let e = vshlq_n_u32::<23>(vreinterpretq_u32_s32(vcvtq_s32_f32(n)));
        let scale = vreinterpretq_f32_u32(vaddq_u32(e, vdupq_n_u32(0x3f80_0000)));

        let c2 = vdupq_n_f32(0.5_f32);
        let c3 = vdupq_n_f32(0.1666666716337204_f32);
        let c4 = vdupq_n_f32(0.0416666679084301_f32);
        let c5 = vdupq_n_f32(0.008333333767950535_f32);
        let c6 = vdupq_n_f32(0.0013888889225199819_f32);
        let c7 = vdupq_n_f32(0.00019841270113829523_f32);

        let r2 = vmulq_f32(r, r);
        let p = vfmaq_f32(c6, c7, r);
        let p = vfmaq_f32(c5, p, r);
        let p = vfmaq_f32(c4, p, r);
        let p = vfmaq_f32(c3, p, r);
        let p = vfmaq_f32(c2, p, r);
        let poly = vfmaq_f32(r, p, r2);
        let y = vfmaq_f32(scale, poly, scale);

        if any_u32(cmp) {
            return special_case_f32(x, y, cmp, crate::math::expf);
        }
        y
    }
}

/// Vector `exp2f` (4x f32).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/exp2f.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN4v_exp2f(x: float32x4_t) -> float32x4_t {
    unsafe {
        let u = vreinterpretq_u32_f32(x);
        let cmp = vcgeq_u32(
            vandq_u32(u, vdupq_n_u32(0x7fff_ffff)),
            vdupq_n_u32(0x42fc_0000),
        );

        let n = vrndnq_f32(x);
        let r = vsubq_f32(x, n);

        let e = vshlq_n_u32::<23>(vreinterpretq_u32_s32(vcvtq_s32_f32(n)));
        let scale = vreinterpretq_f32_u32(vaddq_u32(e, vdupq_n_u32(0x3f80_0000)));

        let c1 = vdupq_n_f32(0.6931471824645996_f32);
        let c2 = vdupq_n_f32(0.24022650718688965_f32);
        let c3 = vdupq_n_f32(0.05550410971045494_f32);
        let c4 = vdupq_n_f32(0.009618129581212997_f32);
        let c5 = vdupq_n_f32(0.0013333558146953583_f32);
        let c6 = vdupq_n_f32(0.00015403530560433865_f32);
        let c7 = vdupq_n_f32(0.000015252733537636232_f32);

        let p = vfmaq_f32(c6, c7, r);
        let p = vfmaq_f32(c5, p, r);
        let p = vfmaq_f32(c4, p, r);
        let p = vfmaq_f32(c3, p, r);
        let p = vfmaq_f32(c2, p, r);
        let p = vfmaq_f32(c1, p, r);
        let poly = vmulq_f32(p, r);
        let y = vfmaq_f32(scale, poly, scale);

        if any_u32(cmp) {
            return special_case_f32(x, y, cmp, crate::math::exp2f);
        }
        y
    }
}

/// Vector `logf` (4x f32).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/logf.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN4v_logf(x: float32x4_t) -> float32x4_t {
    unsafe {
        let u = vreinterpretq_u32_f32(x);
        let cmp = vcgeq_u32(
            vsubq_u32(u, vdupq_n_u32(0x0080_0000)),
            vdupq_n_u32(0x7f00_0000),
        );

        let off = vdupq_n_u32(0x3f35_04f3);
        let tmp = vsubq_u32(u, off);
        let n = vcvtq_f32_s32(vshrq_n_s32::<23>(vreinterpretq_s32_u32(tmp)));
        let iz = vsubq_u32(u, vandq_u32(tmp, vdupq_n_u32(0xff80_0000)));
        let m = vreinterpretq_f32_u32(iz);

        let one = vdupq_n_f32(1.0);
        let s = vdivq_f32(vsubq_f32(m, one), vaddq_f32(m, one));
        let s2 = vmulq_f32(s, s);
        let two_s = vaddq_f32(s, s);

        let p = vfmaq_f32(vdupq_n_f32(1.0_f32 / 7.0_f32), vdupq_n_f32(1.0_f32 / 9.0_f32), s2);
        let p = vfmaq_f32(vdupq_n_f32(1.0_f32 / 5.0_f32), p, s2);
        let p = vfmaq_f32(vdupq_n_f32(1.0_f32 / 3.0_f32), p, s2);
        let log_m = vfmaq_f32(two_s, vmulq_f32(two_s, s2), p);

        let ln2_hi = vdupq_n_f32(0.693145751953125_f32);
        let ln2_lo = vdupq_n_f32(1.428606765330187e-6_f32);
        let y = vfmaq_f32(vfmaq_f32(log_m, n, ln2_lo), n, ln2_hi);

        if any_u32(cmp) {
            return special_case_f32(x, y, cmp, crate::math::logf);
        }
        y
    }
}

/// Vector `log2f` (4x f32).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/log2f.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN4v_log2f(x: float32x4_t) -> float32x4_t {
    unsafe {
        let u = vreinterpretq_u32_f32(x);
        let cmp = vcgeq_u32(
            vsubq_u32(u, vdupq_n_u32(0x0080_0000)),
            vdupq_n_u32(0x7f00_0000),
        );

        let off = vdupq_n_u32(0x3f2a_aaab);
        let tmp = vsubq_u32(u, off);
        let n = vcvtq_f32_s32(vshrq_n_s32::<23>(vreinterpretq_s32_u32(tmp)));
        let iz = vaddq_u32(vandq_u32(tmp, vdupq_n_u32(0x007f_ffff)), off);
        let r = vsubq_f32(vreinterpretq_f32_u32(iz), vdupq_n_f32(1.0));

        // Remez coefficients for log2(1 + r) / r on [-1/3, 1/3] from ARM optimized-routines.
        let c0 = vdupq_n_f32(f32::from_bits(0x3fb8_aa3b)); //  0x1.715476p0f
        let c1 = vdupq_n_f32(f32::from_bits(0xbf38_aa2c)); // -0x1.715458p-1f
        let c2 = vdupq_n_f32(f32::from_bits(0x3ef6_380e)); //  0x1.ec701cp-2f
        let c3 = vdupq_n_f32(f32::from_bits(0xbeb8_b8d2)); // -0x1.7171a4p-2f
        let c4 = vdupq_n_f32(f32::from_bits(0x3e93_d05c)); //  0x1.27a0b8p-2f
        let c5 = vdupq_n_f32(f32::from_bits(0xbe72_8a1f)); // -0x1.e5143ep-3f
        let c6 = vdupq_n_f32(f32::from_bits(0x3e4e_c765)); //  0x1.9d8ecap-3f
        let c7 = vdupq_n_f32(f32::from_bits(0xbe63_3ad8)); // -0x1.c675bp-3f
        let c8 = vdupq_n_f32(f32::from_bits(0x3e4f_24a8)); //  0x1.9e495p-3f

        let r2 = vmulq_f32(r, r);
        let r4 = vmulq_f32(r2, r2);
        let p12 = vfmaq_f32(c1, c2, r);
        let p34 = vfmaq_f32(c3, c4, r);
        let p56 = vfmaq_f32(c5, c6, r);
        let p78 = vfmaq_f32(c7, c8, r);
        let p14 = vfmaq_f32(p12, p34, r2);
        let p58 = vfmaq_f32(p56, p78, r2);
        let p = vfmaq_f32(p14, p58, r4);
        let y = vfmaq_f32(vfmaq_f32(n, c0, r), p, r2);

        if any_u32(cmp) {
            return special_case_f32(x, y, cmp, crate::math::log2f);
        }
        y
    }
}

/// Vector `sinf` (4x f32).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/sinf.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN4v_sinf(x: float32x4_t) -> float32x4_t {
    unsafe {
        let u = vreinterpretq_u32_f32(x);
        let abs_u = vandq_u32(u, vdupq_n_u32(0x7fff_ffff));
        let cmp = vorrq_u32(
            vcgeq_u32(abs_u, vdupq_n_u32(0x4580_0000)),
            vcltq_u32(abs_u, vdupq_n_u32(0x3980_0000)),
        );

        let inv_pi = vdupq_n_f32(0.3183098861837907_f32);
        let pi_1 = vdupq_n_f32(3.140625_f32);
        let pi_2 = vdupq_n_f32(0.0009675025939941406_f32);
        let pi_3 = vdupq_n_f32(1.5099579909783764e-7_f32);

        let n = vrndnq_f32(vmulq_f32(x, inv_pi));
        let odd = vshlq_n_u32::<31>(vreinterpretq_u32_s32(vcvtq_s32_f32(n)));

        let r = vfmsq_f32(vfmsq_f32(vfmsq_f32(x, n, pi_1), n, pi_2), n, pi_3);
        let r2 = vmulq_f32(r, r);
        let r3 = vmulq_f32(r2, r);

        let c1 = vdupq_n_f32(-1.666666716337204e-1_f32);
        let c2 = vdupq_n_f32(8.333333767950535e-3_f32);
        let c3 = vdupq_n_f32(-1.984126982279122e-4_f32);
        let c4 = vdupq_n_f32(2.755731922398589e-6_f32);
        let c5 = vdupq_n_f32(-2.505210838544172e-8_f32);
        let c6 = vdupq_n_f32(1.6059043836821613e-10_f32);

        let p = vfmaq_f32(c5, c6, r2);
        let p = vfmaq_f32(c4, p, r2);
        let p = vfmaq_f32(c3, p, r2);
        let p = vfmaq_f32(c2, p, r2);
        let p = vfmaq_f32(c1, p, r2);
        let y = vfmaq_f32(r, p, r3);
        let y = vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(y), odd));

        if any_u32(cmp) {
            return special_case_f32(x, y, cmp, crate::math::sinf);
        }
        y
    }
}

/// Vector `cosf` (4x f32).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/cosf.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN4v_cosf(x: float32x4_t) -> float32x4_t {
    unsafe {
        let u = vreinterpretq_u32_f32(x);
        let abs_u = vandq_u32(u, vdupq_n_u32(0x7fff_ffff));
        let cmp = vcgeq_u32(abs_u, vdupq_n_u32(0x4580_0000));

        let inv_pi = vdupq_n_f32(0.3183098861837907_f32);
        // 3-part FMA pi split (pi_1 + pi_2 + pi_3 = pi to 72 bits), matching
        // ARM optimized-routines math/aarch64/advsimd/cosf.c.
        let pi_1 = vdupq_n_f32(f32::from_bits(0x4049_0fdb)); //  0x1.921fb6p+1f
        let pi_2 = vdupq_n_f32(f32::from_bits(0xb3bb_bd2e)); // -0x1.777a5cp-24f
        let pi_3 = vdupq_n_f32(f32::from_bits(0xa777_2ced)); // -0x1.ee59dap-49f

        let ax = vreinterpretq_f32_u32(abs_u);
        let half = vdupq_n_f32(0.5_f32);
        let n = vrndnq_f32(vfmaq_f32(half, ax, inv_pi));
        let odd = vshlq_n_u32::<31>(vreinterpretq_u32_s32(vcvtq_s32_f32(n)));
        let n = vsubq_f32(n, half);

        let r = vfmsq_f32(vfmsq_f32(vfmsq_f32(ax, n, pi_1), n, pi_2), n, pi_3);
        let r2 = vmulq_f32(r, r);
        let r3 = vmulq_f32(r2, r);

        let c1 = vdupq_n_f32(-1.666666716337204e-1_f32);
        let c2 = vdupq_n_f32(8.333333767950535e-3_f32);
        let c3 = vdupq_n_f32(-1.984126982279122e-4_f32);
        let c4 = vdupq_n_f32(2.755731922398589e-6_f32);
        let c5 = vdupq_n_f32(-2.505210838544172e-8_f32);
        let c6 = vdupq_n_f32(1.6059043836821613e-10_f32);

        let p = vfmaq_f32(c5, c6, r2);
        let p = vfmaq_f32(c4, p, r2);
        let p = vfmaq_f32(c3, p, r2);
        let p = vfmaq_f32(c2, p, r2);
        let p = vfmaq_f32(c1, p, r2);
        let y = vfmaq_f32(r, p, r3);
        let y = vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(y), odd));

        if any_u32(cmp) {
            return special_case_f32(x, y, cmp, crate::math::cosf);
        }
        y
    }
}

/// Vector `tanhf` (4x f32).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/tanhf.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN4v_tanhf(x: float32x4_t) -> float32x4_t {
    unsafe {
        let u = vreinterpretq_u32_f32(x);
        let sign = vandq_u32(u, vdupq_n_u32(0x8000_0000));
        let u_ax = vandq_u32(u, vdupq_n_u32(0x7fff_ffff));
        let cmp = vorrq_u32(
            vcgeq_u32(u_ax, vdupq_n_u32(0x4110_2cb3)),
            vcltq_u32(u_ax, vdupq_n_u32(0x3980_0000)),
        );

        let ax = vreinterpretq_f32_u32(u_ax);
        let q = expm1_f32_inline(vaddq_f32(ax, ax));
        let y = vdivq_f32(q, vaddq_f32(q, vdupq_n_f32(2.0)));
        let y = vreinterpretq_f32_u32(vorrq_u32(vreinterpretq_u32_f32(y), sign));

        if any_u32(cmp) {
            return special_case_f32(x, y, cmp, crate::math::tanhf);
        }
        y
    }
}

/// Vector `exp` (2x f64).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/exp.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN2v_exp(x: float64x2_t) -> float64x2_t {
    unsafe {
        let u = vreinterpretq_u64_f64(x);
        let cmp = vcgeq_u64(
            vandq_u64(u, vdupq_n_u64(0x7fff_ffff_ffff_ffff)),
            vdupq_n_u64(0x4086_232b_dd7a_bcd2),
        );

        let inv_ln2 = vdupq_n_f64(1.44269504088896340736_f64);
        let ln2_hi = vdupq_n_f64(6.93147180369123816490e-1_f64);
        let ln2_lo = vdupq_n_f64(1.90821492927058770002e-10_f64);

        let n = vrndnq_f64(vmulq_f64(x, inv_ln2));
        let r = vfmsq_f64(vfmsq_f64(x, n, ln2_hi), n, ln2_lo);

        let e = vshlq_n_u64::<52>(vreinterpretq_u64_s64(vcvtq_s64_f64(n)));
        let scale = vreinterpretq_f64_u64(vaddq_u64(e, vdupq_n_u64(0x3ff0_0000_0000_0000)));

        let c2 = vdupq_n_f64(0.5_f64);
        let c3 = vdupq_n_f64(1.66666666666666657415e-1_f64);
        let c4 = vdupq_n_f64(4.16666666666666643537e-2_f64);
        let c5 = vdupq_n_f64(8.33333333333333321769e-3_f64);
        let c6 = vdupq_n_f64(1.38888888888888894190e-3_f64);
        let c7 = vdupq_n_f64(1.98412698412698412529e-4_f64);
        let c8 = vdupq_n_f64(2.48015873015873015661e-5_f64);
        let c9 = vdupq_n_f64(2.75573192239858925106e-6_f64);
        let c10 = vdupq_n_f64(2.75573192239858882749e-7_f64);
        let c11 = vdupq_n_f64(2.50521083854417202251e-8_f64);
        let c12 = vdupq_n_f64(2.08767569878681001867e-9_f64);
        let c13 = vdupq_n_f64(1.60590438368216133410e-10_f64);
        let c14 = vdupq_n_f64(1.14707455977297245379e-11_f64);

        let r2 = vmulq_f64(r, r);
        let p = vfmaq_f64(c13, c14, r);
        let p = vfmaq_f64(c12, p, r);
        let p = vfmaq_f64(c11, p, r);
        let p = vfmaq_f64(c10, p, r);
        let p = vfmaq_f64(c9, p, r);
        let p = vfmaq_f64(c8, p, r);
        let p = vfmaq_f64(c7, p, r);
        let p = vfmaq_f64(c6, p, r);
        let p = vfmaq_f64(c5, p, r);
        let p = vfmaq_f64(c4, p, r);
        let p = vfmaq_f64(c3, p, r);
        let p = vfmaq_f64(c2, p, r);
        let poly = vfmaq_f64(r, p, r2);
        let y = vfmaq_f64(scale, poly, scale);

        if any_u64(cmp) {
            return special_case_f64(x, y, cmp, crate::math::exp);
        }
        y
    }
}

/// Vector `exp2` (2x f64).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/exp2.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN2v_exp2(x: float64x2_t) -> float64x2_t {
    unsafe {
        let u = vreinterpretq_u64_f64(x);
        let cmp = vcgeq_u64(
            vandq_u64(u, vdupq_n_u64(0x7fff_ffff_ffff_ffff)),
            vdupq_n_u64(0x408f_f000_0000_0000),
        );

        let n = vrndnq_f64(x);
        let r = vmulq_f64(vsubq_f64(x, n), vdupq_n_f64(0.69314718055994530942_f64));

        let e = vshlq_n_u64::<52>(vreinterpretq_u64_s64(vcvtq_s64_f64(n)));
        let scale = vreinterpretq_f64_u64(vaddq_u64(e, vdupq_n_u64(0x3ff0_0000_0000_0000)));

        let c2 = vdupq_n_f64(0.5_f64);
        let c3 = vdupq_n_f64(1.66666666666666657415e-1_f64);
        let c4 = vdupq_n_f64(4.16666666666666643537e-2_f64);
        let c5 = vdupq_n_f64(8.33333333333333321769e-3_f64);
        let c6 = vdupq_n_f64(1.38888888888888894190e-3_f64);
        let c7 = vdupq_n_f64(1.98412698412698412529e-4_f64);
        let c8 = vdupq_n_f64(2.48015873015873015661e-5_f64);
        let c9 = vdupq_n_f64(2.75573192239858925106e-6_f64);
        let c10 = vdupq_n_f64(2.75573192239858882749e-7_f64);
        let c11 = vdupq_n_f64(2.50521083854417202251e-8_f64);
        let c12 = vdupq_n_f64(2.08767569878681001867e-9_f64);
        let c13 = vdupq_n_f64(1.60590438368216133410e-10_f64);
        let c14 = vdupq_n_f64(1.14707455977297245379e-11_f64);

        let r2 = vmulq_f64(r, r);
        let p = vfmaq_f64(c13, c14, r);
        let p = vfmaq_f64(c12, p, r);
        let p = vfmaq_f64(c11, p, r);
        let p = vfmaq_f64(c10, p, r);
        let p = vfmaq_f64(c9, p, r);
        let p = vfmaq_f64(c8, p, r);
        let p = vfmaq_f64(c7, p, r);
        let p = vfmaq_f64(c6, p, r);
        let p = vfmaq_f64(c5, p, r);
        let p = vfmaq_f64(c4, p, r);
        let p = vfmaq_f64(c3, p, r);
        let p = vfmaq_f64(c2, p, r);
        let poly = vfmaq_f64(r, p, r2);
        let y = vfmaq_f64(scale, poly, scale);

        if any_u64(cmp) {
            return special_case_f64(x, y, cmp, crate::math::exp2);
        }
        y
    }
}

/// Vector `log` (2x f64).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/log.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN2v_log(x: float64x2_t) -> float64x2_t {
    unsafe {
        let u = vreinterpretq_u64_f64(x);
        let cmp = vcgeq_u64(
            vsubq_u64(u, vdupq_n_u64(0x0010_0000_0000_0000)),
            vdupq_n_u64(0x7fe0_0000_0000_0000),
        );

        let off = vdupq_n_u64(0x3fe6_a09e_667f_3bcd);
        let tmp = vsubq_u64(u, off);
        let n = vcvtq_f64_s64(vshrq_n_s64::<52>(vreinterpretq_s64_u64(tmp)));
        let iz = vsubq_u64(u, vandq_u64(tmp, vdupq_n_u64(0xfff0_0000_0000_0000)));
        let m = vreinterpretq_f64_u64(iz);

        let one = vdupq_n_f64(1.0);
        let s = vdivq_f64(vsubq_f64(m, one), vaddq_f64(m, one));
        let s2 = vmulq_f64(s, s);

        let p = vfmaq_f64(vdupq_n_f64(1.0 / 19.0), vdupq_n_f64(1.0 / 21.0), s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 17.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 15.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 13.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 11.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 9.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 7.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 5.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 3.0), p, s2);
        let log_m = vmulq_f64(vaddq_f64(s, s), vfmaq_f64(one, p, s2));

        let ln2_hi = vdupq_n_f64(6.93147180369123816490e-1_f64);
        let ln2_lo = vdupq_n_f64(1.90821492927058770002e-10_f64);
        let y = vfmaq_f64(vfmaq_f64(log_m, n, ln2_lo), n, ln2_hi);

        if any_u64(cmp) {
            return special_case_f64(x, y, cmp, crate::math::log);
        }
        y
    }
}

/// Vector `log2` (2x f64).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/log2.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN2v_log2(x: float64x2_t) -> float64x2_t {
    unsafe {
        let u = vreinterpretq_u64_f64(x);
        let cmp = vcgeq_u64(
            vsubq_u64(u, vdupq_n_u64(0x0010_0000_0000_0000)),
            vdupq_n_u64(0x7fe0_0000_0000_0000),
        );

        let off = vdupq_n_u64(0x3fe6_a09e_667f_3bcd);
        let tmp = vsubq_u64(u, off);
        let n = vcvtq_f64_s64(vshrq_n_s64::<52>(vreinterpretq_s64_u64(tmp)));
        let iz = vsubq_u64(u, vandq_u64(tmp, vdupq_n_u64(0xfff0_0000_0000_0000)));
        let m = vreinterpretq_f64_u64(iz);

        let one = vdupq_n_f64(1.0);
        let s = vdivq_f64(vsubq_f64(m, one), vaddq_f64(m, one));
        let s2 = vmulq_f64(s, s);

        let p = vfmaq_f64(vdupq_n_f64(1.0 / 19.0), vdupq_n_f64(1.0 / 21.0), s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 17.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 15.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 13.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 11.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 9.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 7.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 5.0), p, s2);
        let p = vfmaq_f64(vdupq_n_f64(1.0 / 3.0), p, s2);
        let two_s = vaddq_f64(s, s);
        let t = vmulq_f64(two_s, s2);

        let inv_ln2_hi = vdupq_n_f64(1.4426950408889634_f64);
        let inv_ln2_lo = vdupq_n_f64(2.0355273740931033e-17_f64);
        let log_m_lo = vfmaq_f64(vmulq_f64(two_s, inv_ln2_lo), vmulq_f64(t, p), inv_ln2_hi);
        let y = vfmaq_f64(vaddq_f64(n, log_m_lo), two_s, inv_ln2_hi);

        if any_u64(cmp) {
            return special_case_f64(x, y, cmp, crate::math::log2);
        }
        y
    }
}

/// Vector `sin` (2x f64).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/sin.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN2v_sin(x: float64x2_t) -> float64x2_t {
    unsafe {
        let u = vreinterpretq_u64_f64(x);
        let abs_u = vandq_u64(u, vdupq_n_u64(0x7fff_ffff_ffff_ffff));
        let cmp = vorrq_u64(
            vcgeq_u64(abs_u, vdupq_n_u64(0x4160_0000_0000_0000)),
            vcltq_u64(abs_u, vdupq_n_u64(0x3e50_0000_0000_0000)),
        );

        let inv_pi = vdupq_n_f64(3.18309886183790671538e-1_f64);
        let pi_1 = vdupq_n_f64(3.14159265358979311600e+0_f64);
        let pi_2 = vdupq_n_f64(1.22464679914735320717e-16_f64);
        let pi_3 = vdupq_n_f64(-2.99476980971833966634e-33_f64);

        let n = vrndnq_f64(vmulq_f64(x, inv_pi));
        let odd = vshlq_n_u64::<63>(vreinterpretq_u64_s64(vcvtq_s64_f64(n)));

        let r = vfmsq_f64(vfmsq_f64(vfmsq_f64(x, n, pi_1), n, pi_2), n, pi_3);
        let r2 = vmulq_f64(r, r);
        let r3 = vmulq_f64(r2, r);

        let c1 = vdupq_n_f64(-1.66666666666666657415e-1_f64);
        let c2 = vdupq_n_f64(8.33333333333333321769e-3_f64);
        let c3 = vdupq_n_f64(-1.98412698412698412529e-4_f64);
        let c4 = vdupq_n_f64(2.75573192239858925106e-6_f64);
        let c5 = vdupq_n_f64(-2.50521083854417202251e-8_f64);
        let c6 = vdupq_n_f64(1.60590438368216133410e-10_f64);
        let c7 = vdupq_n_f64(-7.64716373181981641122e-13_f64);
        let c8 = vdupq_n_f64(2.81145725434552060319e-15_f64);
        let c9 = vdupq_n_f64(-8.22063524662432971696e-18_f64);
        let c10 = vdupq_n_f64(1.95729410633912612308e-20_f64);
        let c11 = vdupq_n_f64(-3.86817017063068403772e-23_f64);

        let p = vfmaq_f64(c10, c11, r2);
        let p = vfmaq_f64(c9, p, r2);
        let p = vfmaq_f64(c8, p, r2);
        let p = vfmaq_f64(c7, p, r2);
        let p = vfmaq_f64(c6, p, r2);
        let p = vfmaq_f64(c5, p, r2);
        let p = vfmaq_f64(c4, p, r2);
        let p = vfmaq_f64(c3, p, r2);
        let p = vfmaq_f64(c2, p, r2);
        let p = vfmaq_f64(c1, p, r2);
        let y = vfmaq_f64(r, p, r3);
        let y = vreinterpretq_f64_u64(veorq_u64(vreinterpretq_u64_f64(y), odd));

        if any_u64(cmp) {
            return special_case_f64(x, y, cmp, crate::math::sin);
        }
        y
    }
}

/// Vector `cos` (2x f64).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/cos.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN2v_cos(x: float64x2_t) -> float64x2_t {
    unsafe {
        let u = vreinterpretq_u64_f64(x);
        let abs_u = vandq_u64(u, vdupq_n_u64(0x7fff_ffff_ffff_ffff));
        let cmp = vcgeq_u64(abs_u, vdupq_n_u64(0x4160_0000_0000_0000));

        let inv_pi = vdupq_n_f64(3.18309886183790671538e-1_f64);
        let pi_1 = vdupq_n_f64(3.14159265358979311600e+0_f64);
        let pi_2 = vdupq_n_f64(1.22464679914735320717e-16_f64);
        let pi_3 = vdupq_n_f64(-2.99476980971833966634e-33_f64);

        let half = vdupq_n_f64(0.5_f64);
        let n = vrndnq_f64(vfmaq_f64(half, x, inv_pi));
        let odd = vshlq_n_u64::<63>(vreinterpretq_u64_s64(vcvtq_s64_f64(n)));
        let n = vsubq_f64(n, half);

        let r = vfmsq_f64(vfmsq_f64(vfmsq_f64(x, n, pi_1), n, pi_2), n, pi_3);
        let r2 = vmulq_f64(r, r);
        let r3 = vmulq_f64(r2, r);

        let c1 = vdupq_n_f64(-1.66666666666666657415e-1_f64);
        let c2 = vdupq_n_f64(8.33333333333333321769e-3_f64);
        let c3 = vdupq_n_f64(-1.98412698412698412529e-4_f64);
        let c4 = vdupq_n_f64(2.75573192239858925106e-6_f64);
        let c5 = vdupq_n_f64(-2.50521083854417202251e-8_f64);
        let c6 = vdupq_n_f64(1.60590438368216133410e-10_f64);
        let c7 = vdupq_n_f64(-7.64716373181981641122e-13_f64);
        let c8 = vdupq_n_f64(2.81145725434552060319e-15_f64);
        let c9 = vdupq_n_f64(-8.22063524662432971696e-18_f64);
        let c10 = vdupq_n_f64(1.95729410633912612308e-20_f64);
        let c11 = vdupq_n_f64(-3.86817017063068403772e-23_f64);

        let p = vfmaq_f64(c10, c11, r2);
        let p = vfmaq_f64(c9, p, r2);
        let p = vfmaq_f64(c8, p, r2);
        let p = vfmaq_f64(c7, p, r2);
        let p = vfmaq_f64(c6, p, r2);
        let p = vfmaq_f64(c5, p, r2);
        let p = vfmaq_f64(c4, p, r2);
        let p = vfmaq_f64(c3, p, r2);
        let p = vfmaq_f64(c2, p, r2);
        let p = vfmaq_f64(c1, p, r2);
        let y = vfmaq_f64(r, p, r3);
        let y = vreinterpretq_f64_u64(veorq_u64(vreinterpretq_u64_f64(y), odd));

        if any_u64(cmp) {
            return special_case_f64(x, y, cmp, crate::math::cos);
        }
        y
    }
}

/// Vector `tanh` (2x f64).
/// Algorithm ported from ARM `optimized-routines`: `math/aarch64/advsimd/tanh.c`.
#[unsafe(no_mangle)]
pub extern "C" fn _ZGVnN2v_tanh(x: float64x2_t) -> float64x2_t {
    unsafe {
        let u = vreinterpretq_u64_f64(x);
        let sign = vandq_u64(u, vdupq_n_u64(0x8000_0000_0000_0000));
        let u_ax = vandq_u64(u, vdupq_n_u64(0x7fff_ffff_ffff_ffff));
        let cmp = vorrq_u64(
            vcgeq_u64(u_ax, vdupq_n_u64(0x4033_0fc1_931f_09ca)),
            vcltq_u64(u_ax, vdupq_n_u64(0x3e40_0000_0000_0000)),
        );

        let ax = vreinterpretq_f64_u64(u_ax);
        let q = expm1_f64_inline(vaddq_f64(ax, ax));
        let y = vdivq_f64(q, vaddq_f64(q, vdupq_n_f64(2.0)));
        let y = vreinterpretq_f64_u64(vorrq_u64(vreinterpretq_u64_f64(y), sign));

        if any_u64(cmp) {
            return special_case_f64(x, y, cmp, crate::math::tanh);
        }
        y
    }
}

pub use _ZGVnN2v_exp as exp2l;
pub use _ZGVnN2v_log as log2l;
pub use _ZGVnN4v_expf as expf4l;
pub use _ZGVnN4v_logf as logf4l;
