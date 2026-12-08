#![no_core]
#![compiler_builtins]
#![feature(no_core, compiler_builtins, lang_items, intrinsics, rustc_attrs)]
#![crate_name = "compiler_builtins"]
#![crate_type = "rlib"]

extern crate core;

use core::intrinsics::{arith_offset, volatile_load, volatile_store};
use core::marker::Copy;

#[rustc_intrinsic]
const fn wrapping_add<T: Copy>(a: T, b: T) -> T;
#[rustc_intrinsic]
const fn wrapping_sub<T: Copy>(a: T, b: T) -> T;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memcpy(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    unsafe { copy_forward(dst, src, n) }
}

#[inline(always)]
unsafe fn copy_forward(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    // This entry is also used for forward memmove when dst is below src.
    #[cfg(all(target_arch = "aarch64", target_pointer_width = "64"))]
    unsafe {
        core::arch::asm!(
            "mov {to}, {destination}",
            "cmp {len}, #8",
            "b.lo 7f",
            // Only equally aligned cursors can both be peeled to 8-byte alignment.
            "eor {a}, {to}, {from}",
            "tst {a}, #7",
            "b.ne 7f",
            "2: tst {to}, #7",
            "b.eq 3f",
            "ldrb {a:w}, [{from}], #1",
            "strb {a:w}, [{to}], #1",
            "sub {len}, {len}, #1",
            "b 2b",
            "3: cmp {len}, #32",
            "b.lo 5f",
            "4: ldp {a}, {b}, [{from}]",
            "ldp {c}, {d}, [{from}, #16]",
            "add {from}, {from}, #32",
            "stp {a}, {b}, [{to}]",
            "stp {c}, {d}, [{to}, #16]",
            "add {to}, {to}, #32",
            "sub {len}, {len}, #32",
            "cmp {len}, #32",
            "b.hs 4b",
            "5: cmp {len}, #8",
            "b.lo 7f",
            "6: ldr {a}, [{from}], #8",
            "str {a}, [{to}], #8",
            "sub {len}, {len}, #8",
            "cmp {len}, #8",
            "b.hs 6b",
            "7: cbz {len}, 9f",
            "8: ldrb {a:w}, [{from}], #1",
            "strb {a:w}, [{to}], #1",
            "subs {len}, {len}, #1",
            "b.ne 8b",
            "9: nop",
            destination = in(reg) dst,
            to = out(reg) _,
            from = inout(reg) src => _,
            len = inout(reg) n => _,
            a = out(reg) _,
            b = out(reg) _,
            c = out(reg) _,
            d = out(reg) _,
            options(nostack),
        );
    }
    #[cfg(not(all(target_arch = "aarch64", target_pointer_width = "64")))]
    {
        let mut i = 0usize;
        while i < n {
            unsafe {
                let byte = volatile_load(arith_offset(src, i as isize));
                volatile_store(arith_offset(dst, i as isize) as *mut u8, byte);
            }
            i = wrapping_add(i, 1);
        }
    }
    dst
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memmove(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    if (dst as usize) <= (src as usize) {
        return unsafe { copy_forward(dst, src, n) };
    }
    let mut i = n;
    while i != 0 {
        i = wrapping_sub(i, 1);
        unsafe {
            let byte = volatile_load(arith_offset(src, i as isize));
            volatile_store(arith_offset(dst, i as isize) as *mut u8, byte);
        }
    }
    dst
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memset(dst: *mut u8, value: i32, n: usize) -> *mut u8 {
    let mut i = 0usize;
    while i < n {
        unsafe { volatile_store(arith_offset(dst, i as isize) as *mut u8, value as u8) };
        i = wrapping_add(i, 1);
    }
    dst
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memcmp(a: *const u8, b: *const u8, n: usize) -> i32 {
    let mut i = 0usize;
    while i < n {
        let left = unsafe { volatile_load(arith_offset(a, i as isize)) };
        let right = unsafe { volatile_load(arith_offset(b, i as isize)) };
        if left != right { return wrapping_sub(left as i32, right as i32); }
        i = wrapping_add(i, 1);
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bcmp(a: *const u8, b: *const u8, n: usize) -> i32 {
    unsafe { memcmp(a, b, n) }
}

/// Bare-metal math runtime entry points the compiler calls for float remainder and rounding.
#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn fmod(x: f64, y: f64) -> f64 {
    let mut uxi = x.to_bits();
    let mut uyi = y.to_bits();
    let mut ex = ((uxi >> 52) & 0x7ff) as i32;
    let mut ey = ((uyi >> 52) & 0x7ff) as i32;
    let sx = uxi & (1u64 << 63);

    if (uyi << 1) == 0 || (uyi << 1) > (0x7ffu64 << 53) || ex == 0x7ff {
        return (x * y) / (x * y);
    }
    if (uxi << 1) <= (uyi << 1) {
        if (uxi << 1) == (uyi << 1) {
            return 0.0 * x;
        }
        return x;
    }

    if ex == 0 {
        let mut i = uxi << 12;
        while (i >> 63) == 0 {
            ex = wrapping_sub(ex, 1);
            i <<= 1;
        }
        uxi <<= wrapping_sub(1, ex) as u32;
    } else {
        uxi &= !0u64 >> 12;
        uxi |= 1u64 << 52;
    }
    if ey == 0 {
        let mut i = uyi << 12;
        while (i >> 63) == 0 {
            ey = wrapping_sub(ey, 1);
            i <<= 1;
        }
        uyi <<= wrapping_sub(1, ey) as u32;
    } else {
        uyi &= !0u64 >> 12;
        uyi |= 1u64 << 52;
    }

    while ex > ey {
        let i = wrapping_sub(uxi, uyi);
        if (i >> 63) == 0 {
            if i == 0 {
                return 0.0 * x;
            }
            uxi = i;
        }
        uxi <<= 1;
        ex = wrapping_sub(ex, 1);
    }
    let i = wrapping_sub(uxi, uyi);
    if (i >> 63) == 0 {
        if i == 0 {
            return 0.0 * x;
        }
        uxi = i;
    }

    while (uxi >> 52) == 0 {
        uxi <<= 1;
        ex = wrapping_sub(ex, 1);
    }
    if ex > 0 {
        uxi = wrapping_sub(uxi, 1u64 << 52);
        uxi |= (ex as u64) << 52;
    } else {
        uxi >>= wrapping_sub(1, ex) as u32;
    }
    uxi |= sx;
    f64::from_bits(uxi)
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn fmodf(x: f32, y: f32) -> f32 {
    let mut uxi = x.to_bits();
    let mut uyi = y.to_bits();
    let mut ex = ((uxi >> 23) & 0xff) as i32;
    let mut ey = ((uyi >> 23) & 0xff) as i32;
    let sx = uxi & (1u32 << 31);

    if (uyi << 1) == 0 || (uyi << 1) > (0xffu32 << 24) || ex == 0xff {
        return (x * y) / (x * y);
    }
    if (uxi << 1) <= (uyi << 1) {
        if (uxi << 1) == (uyi << 1) {
            return 0.0 * x;
        }
        return x;
    }

    if ex == 0 {
        let mut i = uxi << 9;
        while (i >> 31) == 0 {
            ex = wrapping_sub(ex, 1);
            i <<= 1;
        }
        uxi <<= wrapping_sub(1, ex) as u32;
    } else {
        uxi &= !0u32 >> 9;
        uxi |= 1u32 << 23;
    }
    if ey == 0 {
        let mut i = uyi << 9;
        while (i >> 31) == 0 {
            ey = wrapping_sub(ey, 1);
            i <<= 1;
        }
        uyi <<= wrapping_sub(1, ey) as u32;
    } else {
        uyi &= !0u32 >> 9;
        uyi |= 1u32 << 23;
    }

    while ex > ey {
        let i = wrapping_sub(uxi, uyi);
        if (i >> 31) == 0 {
            if i == 0 {
                return 0.0 * x;
            }
            uxi = i;
        }
        uxi <<= 1;
        ex = wrapping_sub(ex, 1);
    }
    let i = wrapping_sub(uxi, uyi);
    if (i >> 31) == 0 {
        if i == 0 {
            return 0.0 * x;
        }
        uxi = i;
    }

    while (uxi >> 23) == 0 {
        uxi <<= 1;
        ex = wrapping_sub(ex, 1);
    }
    if ex > 0 {
        uxi = wrapping_sub(uxi, 1u32 << 23);
        uxi |= (ex as u32) << 23;
    } else {
        uxi >>= wrapping_sub(1, ex) as u32;
    }
    uxi |= sx;
    f32::from_bits(uxi)
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn trunc(x: f64) -> f64 {
    let bits = x.to_bits();
    let e = wrapping_sub(((bits >> 52) & 0x7ff) as i32, 1023);
    if e >= 52 {
        return x;
    }
    if e < 0 {
        return f64::from_bits(bits & (1u64 << 63));
    }
    let mask = !0u64 >> wrapping_add(e, 12) as u32;
    f64::from_bits(bits & !mask)
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn truncf(x: f32) -> f32 {
    let bits = x.to_bits();
    let e = wrapping_sub(((bits >> 23) & 0xff) as i32, 127);
    if e >= 23 {
        return x;
    }
    if e < 0 {
        return f32::from_bits(bits & (1u32 << 31));
    }
    let mask = !0u32 >> wrapping_add(e, 9) as u32;
    f32::from_bits(bits & !mask)
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn floor(x: f64) -> f64 {
    let t = trunc(x);
    if x < 0.0 && t != x {
        t - 1.0
    } else {
        t
    }
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn floorf(x: f32) -> f32 {
    let t = truncf(x);
    if x < 0.0 && t != x {
        t - 1.0
    } else {
        t
    }
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn ceil(x: f64) -> f64 {
    let t = trunc(x);
    if x > 0.0 && t != x {
        t + 1.0
    } else {
        t
    }
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn ceilf(x: f32) -> f32 {
    let t = truncf(x);
    if x > 0.0 && t != x {
        t + 1.0
    } else {
        t
    }
}
