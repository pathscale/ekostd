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
    #[cfg(all(target_arch = "aarch64", target_pointer_width = "64"))]
    unsafe {
        core::arch::asm!(
            "add {to}, {destination}, {len}",
            "add {from}, {source}, {len}",
            "cmp {len}, #8",
            "b.lo 7f",
            // Only equally aligned end cursors can both be peeled to 8-byte alignment.
            "eor {a}, {to}, {from}",
            "tst {a}, #7",
            "b.ne 7f",
            "2: tst {to}, #7",
            "b.eq 3f",
            "ldrb {a:w}, [{from}, #-1]!",
            "strb {a:w}, [{to}, #-1]!",
            "sub {len}, {len}, #1",
            "b 2b",
            "3: cmp {len}, #32",
            "b.lo 5f",
            "4: sub {from}, {from}, #32",
            "ldp {a}, {b}, [{from}]",
            "ldp {c}, {d}, [{from}, #16]",
            "sub {to}, {to}, #32",
            "stp {a}, {b}, [{to}]",
            "stp {c}, {d}, [{to}, #16]",
            "sub {len}, {len}, #32",
            "cmp {len}, #32",
            "b.hs 4b",
            "5: cmp {len}, #8",
            "b.lo 7f",
            "6: ldr {a}, [{from}, #-8]!",
            "str {a}, [{to}, #-8]!",
            "sub {len}, {len}, #8",
            "cmp {len}, #8",
            "b.hs 6b",
            "7: cbz {len}, 9f",
            "8: ldrb {a:w}, [{from}, #-1]!",
            "strb {a:w}, [{to}, #-1]!",
            "subs {len}, {len}, #1",
            "b.ne 8b",
            "9: nop",
            destination = in(reg) dst,
            source = in(reg) src,
            to = out(reg) _,
            from = out(reg) _,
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
        let mut i = n;
        while i != 0 {
            i = wrapping_sub(i, 1);
            unsafe {
                let byte = volatile_load(arith_offset(src, i as isize));
                volatile_store(arith_offset(dst, i as isize) as *mut u8, byte);
            }
        }
    }
    dst
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memset(dst: *mut u8, value: i32, n: usize) -> *mut u8 {
    let byte = value as u8;
    #[cfg(all(target_arch = "aarch64", target_pointer_width = "64"))]
    unsafe {
        let word = (byte as u64) * 0x0101_0101_0101_0101u64;
        core::arch::asm!(
            "mov {to}, {destination}",
            "cmp {len}, #64",
            "b.lo 5f",
            "dup v0.16b, {w:w}",
            // Fast path for large zero-fills (byte == 0 && n >= 256) using DC ZVA.
            // Checks DZP == 0 (bit 4) and BS == 4 (64-byte cache line) via dczid_el0.
            "cbnz {w}, 0f",
            "cmp {len}, #256",
            "b.lo 0f",
            "mrs {tmp}, dczid_el0",
            "and {tmp}, {tmp}, #0x1f",
            "cmp {tmp}, #4",
            "b.ne 0f",
            // Initial 64B store at dst (safe because n >= 256), then align cursor to 64B.
            "stp q0, q0, [{to}]",
            "stp q0, q0, [{to}, #32]",
            "add {end}, {destination}, {len}",
            "add {to}, {to}, #64",
            "and {to}, {to}, #-64",
            "and {tmp}, {end}, #-64",
            "sub {len}, {tmp}, {to}",
            // 256B/iter DC ZVA loop (4 x 64B cache lines).
            "cmp {len}, #256",
            "b.lo 14f",
            "13: dc zva, {to}",
            "add {tmp}, {to}, #64",
            "dc zva, {tmp}",
            "add {tmp}, {to}, #128",
            "dc zva, {tmp}",
            "add {tmp}, {to}, #192",
            "dc zva, {tmp}",
            "add {to}, {to}, #256",
            "sub {len}, {len}, #256",
            "cmp {len}, #256",
            "b.hs 13b",
            // 64B/iter DC ZVA tail loop while p < end_zva.
            "14: cbz {len}, 16f",
            "15: dc zva, {to}",
            "add {to}, {to}, #64",
            "subs {len}, {len}, #64",
            "b.ne 15b",
            // Overlapping 64B tail store at [dst + n - 64, dst + n).
            "16: stp q0, q0, [{end}, #-64]",
            "stp q0, q0, [{end}, #-32]",
            "b 9f",
            // Align destination to 16 bytes (len >= 64, so at most 15 bytes peeled).
            "0: tst {to}, #15",
            "b.eq 1f",
            "strb {w:w}, [{to}], #1",
            "sub {len}, {len}, #1",
            "b 0b",
            // 128B/iter NEON store loop.
            "1: cmp {len}, #128",
            "b.lo 3f",
            "2: stp q0, q0, [{to}]",
            "stp q0, q0, [{to}, #32]",
            "stp q0, q0, [{to}, #64]",
            "stp q0, q0, [{to}, #96]",
            "add {to}, {to}, #128",
            "sub {len}, {len}, #128",
            "cmp {len}, #128",
            "b.hs 2b",
            // 32B/iter NEON tail loop.
            "3: cmp {len}, #32",
            "b.lo 4f",
            "10: stp q0, q0, [{to}], #32",
            "sub {len}, {len}, #32",
            "cmp {len}, #32",
            "b.hs 10b",
            // Optional 16B NEON tail.
            "4: cmp {len}, #16",
            "b.lo 6f",
            "str q0, [{to}], #16",
            "sub {len}, {len}, #16",
            "b 6f",
            // Small-fill path (n < 64): align to 8 bytes before scalar 8B stores.
            "5: cmp {len}, #8",
            "b.lo 7f",
            "11: tst {to}, #7",
            "b.eq 6f",
            "strb {w:w}, [{to}], #1",
            "sub {len}, {len}, #1",
            "b 11b",
            // 8B scalar tail loop (destination is at least 8-byte aligned).
            "6: cmp {len}, #8",
            "b.lo 7f",
            "12: str {w}, [{to}], #8",
            "sub {len}, {len}, #8",
            "cmp {len}, #8",
            "b.hs 12b",
            // Byte tail.
            "7: cbz {len}, 9f",
            "8: strb {w:w}, [{to}], #1",
            "subs {len}, {len}, #1",
            "b.ne 8b",
            "9: nop",
            destination = in(reg) dst,
            to = out(reg) _,
            len = inout(reg) n => _,
            w = in(reg) word,
            tmp = out(reg) _,
            end = out(reg) _,
            out("v0") _,
            options(nostack),
        );
    }
    #[cfg(not(all(target_arch = "aarch64", target_pointer_width = "64")))]
    {
        let mut i = 0usize;
        // Align to 8-byte boundary before wide stores.
        while i < n && (wrapping_add(dst as usize, i) & 7) != 0 {
            unsafe { volatile_store(arith_offset(dst, i as isize) as *mut u8, byte) };
            i = wrapping_add(i, 1);
        }
        if wrapping_sub(n, i) >= 8 {
            let word = (byte as u64) * 0x0101_0101_0101_0101u64;
            while wrapping_sub(n, i) >= 32 {
                let p = unsafe { arith_offset(dst, i as isize) } as *mut u64;
                unsafe {
                    volatile_store(p, word);
                    volatile_store(arith_offset(p, 1) as *mut u64, word);
                    volatile_store(arith_offset(p, 2) as *mut u64, word);
                    volatile_store(arith_offset(p, 3) as *mut u64, word);
                }
                i = wrapping_add(i, 32);
            }
            while wrapping_sub(n, i) >= 8 {
                let p = unsafe { arith_offset(dst, i as isize) } as *mut u64;
                unsafe { volatile_store(p, word) };
                i = wrapping_add(i, 8);
            }
        }
        while i < n {
            unsafe { volatile_store(arith_offset(dst, i as isize) as *mut u8, byte) };
            i = wrapping_add(i, 1);
        }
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

/// Bare-metal math runtime entry points delegating to the vendored libm shim.
#[cfg(target_os = "none")]
unsafe extern "C" {
    fn __eko_libm_fmod(x: f64, y: f64) -> f64;
    fn __eko_libm_fmodf(x: f32, y: f32) -> f32;
    fn __eko_libm_trunc(x: f64) -> f64;
    fn __eko_libm_truncf(x: f32) -> f32;
    fn __eko_libm_floor(x: f64) -> f64;
    fn __eko_libm_floorf(x: f32) -> f32;
    fn __eko_libm_ceil(x: f64) -> f64;
    fn __eko_libm_ceilf(x: f32) -> f32;
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn fmod(x: f64, y: f64) -> f64 {
    unsafe { __eko_libm_fmod(x, y) }
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn fmodf(x: f32, y: f32) -> f32 {
    unsafe { __eko_libm_fmodf(x, y) }
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn trunc(x: f64) -> f64 {
    unsafe { __eko_libm_trunc(x) }
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn truncf(x: f32) -> f32 {
    unsafe { __eko_libm_truncf(x) }
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn floor(x: f64) -> f64 {
    unsafe { __eko_libm_floor(x) }
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn floorf(x: f32) -> f32 {
    unsafe { __eko_libm_floorf(x) }
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn ceil(x: f64) -> f64 {
    unsafe { __eko_libm_ceil(x) }
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn ceilf(x: f32) -> f32 {
    unsafe { __eko_libm_ceilf(x) }
}
