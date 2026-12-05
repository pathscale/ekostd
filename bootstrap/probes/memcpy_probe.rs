#![no_std]
#![no_main]

extern crate compiler_builtins;
extern crate core;

use core::hint::black_box;
use core::mem::{MaybeUninit, size_of};

const CAP: usize = 8192 + 64;

#[repr(align(32))]
struct Buffer([u8; CAP]);

#[repr(C, align(32))]
struct Padded {
    tag: u8,
    ptr: *const u32,
}

type CopyFn = unsafe extern "C" fn(*mut u8, *const u8, usize) -> *mut u8;

fn check(copy: CopyFn, src: &Buffer, dst: &mut Buffer, s: usize, d: usize, n: usize) -> bool {
    let mut i = 0;
    while i < CAP {
        dst.0[i] = 0xa5;
        i += 1;
    }
    let to = unsafe { dst.0.as_mut_ptr().add(d) };
    let from = unsafe { src.0.as_ptr().add(s) };
    if unsafe { copy(to, from, n) } != to {
        return false;
    }
    i = 0;
    while i < CAP {
        let expected = if i >= d && i - d < n { src.0[s + i - d] } else { 0xa5 };
        if dst.0[i] != expected {
            return false;
        }
        i += 1;
    }
    true
}

// Call from a runner linked with the compiler_builtins under review.
#[unsafe(no_mangle)]
pub extern "C" fn compiler_builtins_memcpy_probe() -> u32 {
    let copy = black_box(compiler_builtins::memcpy as CopyFn);
    let null = core::ptr::null_mut::<u8>();
    if unsafe { copy(null, null as *const u8, 0) } != null {
        return 1;
    }

    let mut src = Buffer([0; CAP]);
    let mut dst = Buffer([0; CAP]);
    let mut i = 0;
    while i < CAP {
        src.0[i] = (i.wrapping_mul(113) ^ (i >> 5) ^ (i >> 8)) as u8;
        i += 1;
    }
    let mut s = 0;
    while s < 8 {
        let mut d = 0;
        while d < 8 {
            let mut n = 0;
            while n <= 80 {
                if !check(copy, &src, &mut dst, 16 + s, 16 + d, n) {
                    return 2;
                }
                n += 1;
            }
            if !check(copy, &src, &mut dst, 16 + s, 16 + d, 8191) {
                return 3;
            }
            d += 1;
        }
        s += 1;
    }

    let move_bytes = black_box(compiler_builtins::memmove as CopyFn);
    for from in 0..16 {
        for to in 0..16 {
            for len in [0, 1, 7, 8, 31, 32, 65] {
                dst.0[..96].copy_from_slice(&src.0[..96]);
                let base = dst.0.as_mut_ptr();
                unsafe {
                    if move_bytes(base.add(to), base.add(from), len) != base.add(to) {
                        return 5;
                    }
                }
                for i in 0..96 {
                    let expected = if i >= to && i - to < len { from + (i - to) } else { i };
                    if dst.0[i] != src.0[expected] {
                        return 6;
                    }
                }
            }
        }
    }

    let value = black_box(0x12345678u32);
    let src = Padded { tag: 0x51, ptr: &raw const value };
    let mut dst = MaybeUninit::<Padded>::uninit();
    unsafe {
        copy(dst.as_mut_ptr().cast(), (&raw const src).cast(), size_of::<Padded>());
        let out = dst.assume_init_ref();
        if out.tag != 0x51 || out.ptr != src.ptr || *out.ptr != value {
            return 4;
        }
    }
    0
}

unsafe extern "C" {
    fn abort() -> !;
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    unsafe { abort() }
}

#[unsafe(no_mangle)]
pub extern "C" fn main() -> i32 {
    compiler_builtins_memcpy_probe() as i32
}
