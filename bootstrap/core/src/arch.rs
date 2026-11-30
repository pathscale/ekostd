//! Architecture-specific operations.
//!
//! Only the NEON, SSE2, AVX and AVX2 operations that crates in our own graphs call are here, and they are
//! written as ordinary lane-by-lane Rust over plain arrays. That keeps this `core` free of vector language
//! items, so any compiler that can compile a loop can compile these; turning them back into vector
//! instructions is the optimizer's job. `CPUID` and `XGETBV` are inline assembly.

/// Inline assembly. Expanded by the compiler.
#[rustc_builtin_macro]
pub macro asm("assembly template", $(operands,)* $(options($(option),*))?) {
    /* compiler built-in */
}

/// Module-level assembly. Expanded by the compiler.
#[rustc_builtin_macro]
pub macro global_asm("assembly template", $(operands,)* $(options($(option),*))?) {
    /* compiler built-in */
}

/// Naked function inline assembly. Expanded by the compiler.
#[rustc_builtin_macro]
pub macro naked_asm("assembly template", $(operands,)* $(options($(option),*))?) {
    /* compiler built-in */
}

#[cfg(target_arch = "x86_64")]
pub mod x86_64 {
    #![allow(non_camel_case_types)]
    // The SSE2, AVX and AVX2 operations that crates in our own graphs call (`memchr`, `hashbrown`),
    // written lane by lane like the NEON ones in `aarch64`, and the `CPUID` and `XGETBV` instructions,
    // which are inline assembly because no loop computes them. Signatures, `unsafe` and
    // `#[target_feature]` are upstream's.
    //
    // A vector is an aligned `repr(C)` struct, not a `repr(simd)` type, so it is passed in memory, not
    // in an XMM or YMM register. Everything that calls these is compiled against this `core`, so that
    // is consistent; it would not be across an `extern "C"` boundary that takes or returns a vector.
    use crate::clone::Clone;
    use crate::marker::Copy;

    /// 128 bits in memory order: byte `i` is the byte a store writes at offset `i`.
    #[repr(C, align(16))]
    pub struct __m128i(pub(crate) [i64; 2]);
    /// 256 bits in memory order: byte `i` is the byte a store writes at offset `i`.
    #[repr(C, align(32))]
    pub struct __m256i(pub(crate) [i64; 4]);

    impl Copy for __m128i {}
    impl Clone for __m128i { fn clone(&self) -> Self { *self } }
    impl crate::fmt::Debug for __m128i {
        fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
            crate::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl Copy for __m256i {}
    impl Clone for __m256i { fn clone(&self) -> Self { *self } }
    impl crate::fmt::Debug for __m256i {
        fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
            crate::fmt::Debug::fmt(&self.0, f)
        }
    }

    // A vector's bytes are its memory, so a byte view is the same 16 or 32 bytes reinterpreted.
    fn bytes128(a: __m128i) -> [i8; 16] { unsafe { crate::mem::transmute::<__m128i, [i8; 16]>(a) } }
    fn from_bytes128(b: [i8; 16]) -> __m128i { unsafe { crate::mem::transmute::<[i8; 16], __m128i>(b) } }
    fn bytes256(a: __m256i) -> [i8; 32] { unsafe { crate::mem::transmute::<__m256i, [i8; 32]>(a) } }
    fn from_bytes256(b: [i8; 32]) -> __m256i { unsafe { crate::mem::transmute::<[i8; 32], __m256i>(b) } }

    /// One loop over the bytes: byte `i` of the result is `$body`.
    macro_rules! byte_lanes {
        ($n:expr, |$i:ident| $body:expr) => {{
            let mut out = [0i8; $n];
            let mut $i = 0;
            while $i < $n { out[$i] = $body; $i += 1; }
            out
        }};
    }

    // SSE2: 128 bits.

    /// Sixteen copies of `a`.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_set1_epi8(a: i8) -> __m128i { from_bytes128([a; 16]) }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_setzero_si128() -> __m128i { __m128i([0; 2]) }
    /// All ones in each byte where `a` and `b` are equal, zero elsewhere.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cmpeq_epi8(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (bytes128(a), bytes128(b));
        from_bytes128(byte_lanes!(16, |i| if a[i] == b[i] { -1 } else { 0 }))
    }
    /// All ones in each byte where `a` is greater than `b` as signed bytes, zero elsewhere.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cmpgt_epi8(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (bytes128(a), bytes128(b));
        from_bytes128(byte_lanes!(16, |i| if a[i] > b[i] { -1 } else { 0 }))
    }
    /// Bit `i` is the top bit of byte `i`; bits 16 to 31 are zero.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_movemask_epi8(a: __m128i) -> i32 {
        let a = bytes128(a);
        let mut mask = 0i32;
        let mut i = 0;
        while i < 16 {
            if a[i] < 0 { mask = mask | (1i32 << (i as u32)); }
            i += 1;
        }
        mask
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_and_si128(a: __m128i, b: __m128i) -> __m128i { __m128i([a.0[0] & b.0[0], a.0[1] & b.0[1]]) }
    /// `!a & b`.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_andnot_si128(a: __m128i, b: __m128i) -> __m128i { __m128i([!a.0[0] & b.0[0], !a.0[1] & b.0[1]]) }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_or_si128(a: __m128i, b: __m128i) -> __m128i { __m128i([a.0[0] | b.0[0], a.0[1] | b.0[1]]) }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_xor_si128(a: __m128i, b: __m128i) -> __m128i { __m128i([a.0[0] ^ b.0[0], a.0[1] ^ b.0[1]]) }
    /// The low 32 bits.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cvtsi128_si32(a: __m128i) -> i32 { a.0[0] as i32 }
    /// The low 64 bits.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cvtsi128_si64(a: __m128i) -> i64 { a.0[0] }
    /// Each byte is `a - b`, wrapping.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_sub_epi8(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (bytes128(a), bytes128(b));
        from_bytes128(byte_lanes!(16, |i| a[i].wrapping_sub(b[i])))
    }
    /// Each byte is the smaller of the two, compared as unsigned.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_min_epu8(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (bytes128(a), bytes128(b));
        from_bytes128(byte_lanes!(16, |i| if (a[i] as u8) < (b[i] as u8) { a[i] } else { b[i] }))
    }
    /// Each byte is the larger of the two, compared as unsigned.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_max_epu8(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (bytes128(a), bytes128(b));
        from_bytes128(byte_lanes!(16, |i| if (a[i] as u8) > (b[i] as u8) { a[i] } else { b[i] }))
    }
    /// The same 16-bit value in each of the eight lanes.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_set1_epi16(a: i16) -> __m128i {
        let lane = a as u16 as u64;
        let word = (lane | lane << 16 | lane << 32 | lane << 48) as i64;
        __m128i([word, word])
    }
    /// Each 16-bit lane shifted right by `IMM8` bits, zeros shifted in; a count above 15 gives zero.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_srli_epi16<const IMM8: i32>(a: __m128i) -> __m128i {
        let mut out = [0i64; 2];
        let mut half = 0;
        while half < 2 {
            let mut lane = 0;
            while lane < 4 {
                let value = ((a.0[half] as u64) >> (16 * lane)) as u16;
                let shifted = if IMM8 as u32 > 15 { 0 } else { value >> (IMM8 as u32) };
                out[half] |= ((shifted as u64) << (16 * lane)) as i64;
                lane += 1;
            }
            half += 1;
        }
        __m128i(out)
    }
    /// The eight signed 16-bit lanes of `a`, then of `b`, each saturated to an unsigned byte.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_packus_epi16(a: __m128i, b: __m128i) -> __m128i {
        let mut out = [0i8; 16];
        let mut i = 0;
        while i < 16 {
            let source = if i < 8 { a } else { b };
            let lane = i % 8;
            let value = ((source.0[lane / 4] as u64) >> (16 * (lane % 4))) as u16 as i16;
            let byte = if value < 0 { 0u8 } else if value > 255 { 255u8 } else { value as u8 };
            out[i] = byte as i8;
            i += 1;
        }
        from_bytes128(out)
    }
    /// Reads 16 bytes. Defined for any `mem_addr`, aligned or not, as the unaligned load is.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub unsafe fn _mm_load_si128(mem_addr: *const __m128i) -> __m128i {
        unsafe { crate::ptr::read_unaligned(mem_addr) }
    }
    /// Reads 16 bytes. `mem_addr` need not be aligned.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub unsafe fn _mm_loadu_si128(mem_addr: *const __m128i) -> __m128i {
        unsafe { crate::ptr::read_unaligned(mem_addr) }
    }
    /// Writes 16 bytes. Defined for any `mem_addr`, aligned or not, as the unaligned store is.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub unsafe fn _mm_store_si128(mem_addr: *mut __m128i, a: __m128i) {
        unsafe { crate::ptr::write_unaligned(mem_addr, a) }
    }
    /// Writes 16 bytes. `mem_addr` need not be aligned.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub unsafe fn _mm_storeu_si128(mem_addr: *mut __m128i, a: __m128i) {
        unsafe { crate::ptr::write_unaligned(mem_addr, a) }
    }

    // AVX and AVX2: 256 bits. Upstream puts set1, setzero, load and store under AVX and the rest under AVX2.

    /// Thirty-two copies of `a`.
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_set1_epi8(a: i8) -> __m256i { from_bytes256([a; 32]) }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_setzero_si256() -> __m256i { __m256i([0; 4]) }
    /// Reads 32 bytes. Defined for any `mem_addr`, aligned or not, as the unaligned load is.
    #[inline]
    #[target_feature(enable = "avx")]
    pub unsafe fn _mm256_load_si256(mem_addr: *const __m256i) -> __m256i {
        unsafe { crate::ptr::read_unaligned(mem_addr) }
    }
    /// Reads 32 bytes. `mem_addr` need not be aligned.
    #[inline]
    #[target_feature(enable = "avx")]
    pub unsafe fn _mm256_loadu_si256(mem_addr: *const __m256i) -> __m256i {
        unsafe { crate::ptr::read_unaligned(mem_addr) }
    }
    /// Writes 32 bytes. `mem_addr` need not be aligned.
    #[inline]
    #[target_feature(enable = "avx")]
    pub unsafe fn _mm256_storeu_si256(mem_addr: *mut __m256i, a: __m256i) {
        unsafe { crate::ptr::write_unaligned(mem_addr, a) }
    }
    /// All ones in each byte where `a` and `b` are equal, zero elsewhere.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_cmpeq_epi8(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (bytes256(a), bytes256(b));
        from_bytes256(byte_lanes!(32, |i| if a[i] == b[i] { -1 } else { 0 }))
    }
    /// Bit `i` is the top bit of byte `i`, all 32 bits, so the result is negative when byte 31's top bit is set.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_movemask_epi8(a: __m256i) -> i32 {
        let a = bytes256(a);
        let mut mask = 0i32;
        let mut i = 0;
        while i < 32 {
            if a[i] < 0 { mask = mask | (1i32 << (i as u32)); }
            i += 1;
        }
        mask
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_and_si256(a: __m256i, b: __m256i) -> __m256i {
        __m256i([a.0[0] & b.0[0], a.0[1] & b.0[1], a.0[2] & b.0[2], a.0[3] & b.0[3]])
    }
    /// `!a & b`.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_andnot_si256(a: __m256i, b: __m256i) -> __m256i {
        __m256i([!a.0[0] & b.0[0], !a.0[1] & b.0[1], !a.0[2] & b.0[2], !a.0[3] & b.0[3]])
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_or_si256(a: __m256i, b: __m256i) -> __m256i {
        __m256i([a.0[0] | b.0[0], a.0[1] | b.0[1], a.0[2] | b.0[2], a.0[3] | b.0[3]])
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_xor_si256(a: __m256i, b: __m256i) -> __m256i {
        __m256i([a.0[0] ^ b.0[0], a.0[1] ^ b.0[1], a.0[2] ^ b.0[2], a.0[3] ^ b.0[3]])
    }

    // CPUID and XGETBV.

    /// The four registers `CPUID` leaves behind.
    #[derive(crate::clone::Clone, crate::marker::Copy, crate::cmp::PartialEq, crate::cmp::Eq, crate::fmt::Debug)]
    pub struct CpuidResult {
        pub eax: u32,
        pub ebx: u32,
        pub ecx: u32,
        pub edx: u32,
    }

    /// `CPUID` with `leaf` in `eax` and `sub_leaf` in `ecx`. `rbx` is reserved by the code generator,
    /// so its value is moved out through a scratch register and restored, as upstream does.
    #[inline]
    pub fn __cpuid_count(leaf: u32, sub_leaf: u32) -> CpuidResult {
        let eax: u32;
        let ebx: u32;
        let ecx: u32;
        let edx: u32;
        unsafe {
            crate::arch::asm!(
                "mov {0:r}, rbx",
                "cpuid",
                "xchg {0:r}, rbx",
                out(reg) ebx,
                inout("eax") leaf => eax,
                inout("ecx") sub_leaf => ecx,
                out("edx") edx,
                options(nostack, preserves_flags),
            );
        }
        CpuidResult { eax, ebx, ecx, edx }
    }
    /// `CPUID` with `leaf` in `eax` and zero in `ecx`.
    #[inline]
    pub fn __cpuid(leaf: u32) -> CpuidResult { __cpuid_count(leaf, 0) }
    /// The extended control register `xcr_no`: `edx` is the high half, `eax` the low one. Raises #UD
    /// unless the operating system has set `CR4.OSXSAVE`.
    #[inline]
    #[target_feature(enable = "xsave")]
    pub unsafe fn _xgetbv(xcr_no: u32) -> u64 {
        let eax: u32;
        let edx: u32;
        unsafe {
            crate::arch::asm!(
                "xgetbv",
                in("ecx") xcr_no,
                out("eax") eax,
                out("edx") edx,
                options(nomem, nostack, preserves_flags),
            );
        }
        ((edx as u64) << 32) | (eax as u64)
    }

    /// Orders every earlier store before every later one (`SFENCE`).
    #[inline]
    #[target_feature(enable = "sse")]
    pub unsafe fn _mm_sfence() {
        unsafe { crate::arch::asm!("sfence", options(nostack, preserves_flags)) }
    }

    /// Orders every earlier load and store before every later one (`MFENCE`).
    #[inline]
    #[target_feature(enable = "sse2")]
    pub unsafe fn _mm_mfence() {
        unsafe { crate::arch::asm!("mfence", options(nostack, preserves_flags)) }
    }

    /// Reads 16 bytes from an aligned address with the non-temporal hint (`MOVNTDQA`), which is
    /// what makes a read of write-combining memory use the streaming load buffers.
    #[inline]
    #[target_feature(enable = "sse4.1")]
    pub unsafe fn _mm_stream_load_si128(mem_addr: *const __m128i) -> __m128i {
        let mut out = __m128i([0; 2]);
        unsafe {
            crate::arch::asm!(
                "movntdqa {t}, xmmword ptr [{p}]",
                "movdqu xmmword ptr [{o}], {t}",
                p = in(reg) mem_addr,
                o = in(reg) &mut out as *mut __m128i,
                t = out(xmm_reg) _,
                options(nostack, preserves_flags),
            );
        }
        out
    }
}

#[cfg(target_arch = "aarch64")]
pub mod aarch64 {
    #![allow(non_camel_case_types)]
    use crate::clone::Clone;
    use crate::marker::Copy;

    macro_rules! vector {
        ($($name:ident: [$lane:ty; $n:expr], align $align:literal;)*) => {$(
            #[repr(C, align($align))]
            pub struct $name(pub(crate) [$lane; $n]);
            impl Copy for $name {}
            impl Clone for $name { fn clone(&self) -> Self { *self } }
            impl crate::fmt::Debug for $name {
                fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
                    crate::fmt::Debug::fmt(&self.0, f)
                }
            }
        )*};
    }
    vector! {
        uint8x8_t: [u8; 8], align 8;
        int8x8_t: [i8; 8], align 8;
        int16x4_t: [i16; 4], align 8;
        uint16x4_t: [u16; 4], align 8;
        int32x2_t: [i32; 2], align 8;
        uint32x2_t: [u32; 2], align 8;
        float32x2_t: [f32; 2], align 8;
        uint64x1_t: [u64; 1], align 8;
        float64x1_t: [f64; 1], align 8;
        uint8x16_t: [u8; 16], align 16;
        uint16x8_t: [u16; 8], align 16;
        int16x8_t: [i16; 8], align 16;
        int32x4_t: [i32; 4], align 16;
        uint32x4_t: [u32; 4], align 16;
        float32x4_t: [f32; 4], align 16;
        int64x2_t: [i64; 2], align 16;
        uint64x2_t: [u64; 2], align 16;
        float64x2_t: [f64; 2], align 16;
    }

    macro_rules! vector_pair {
        ($($name:ident: $elem:ty;)*) => {$(
            #[repr(C)]
            pub struct $name(pub $elem, pub $elem);
            impl Copy for $name {}
            impl Clone for $name { fn clone(&self) -> Self { *self } }
            impl crate::fmt::Debug for $name {
                fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
                    f.debug_tuple(stringify!($name)).field(&self.0).field(&self.1).finish()
                }
            }
        )*};
    }
    vector_pair! {
        float32x2x2_t: float32x2_t;
        float32x4x2_t: float32x4_t;
        float64x2x2_t: float64x2_t;
        int32x2x2_t: int32x2_t;
    }

    macro_rules! vector_triple {
        ($($name:ident: $elem:ty;)*) => {$(
            #[repr(C)]
            pub struct $name(pub $elem, pub $elem, pub $elem);
            impl Copy for $name {}
            impl Clone for $name { fn clone(&self) -> Self { *self } }
            impl crate::fmt::Debug for $name {
                fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
                    f.debug_tuple(stringify!($name))
                        .field(&self.0)
                        .field(&self.1)
                        .field(&self.2)
                        .finish()
                }
            }
        )*};
    }
    vector_triple! {
        float32x4x3_t: float32x4_t;
        float64x2x3_t: float64x2_t;
    }

    macro_rules! vector_quad {
        ($($name:ident: $elem:ty;)*) => {$(
            #[repr(C)]
            pub struct $name(pub $elem, pub $elem, pub $elem, pub $elem);
            impl Copy for $name {}
            impl Clone for $name { fn clone(&self) -> Self { *self } }
            impl crate::fmt::Debug for $name {
                fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
                    f.debug_tuple(stringify!($name))
                        .field(&self.0)
                        .field(&self.1)
                        .field(&self.2)
                        .field(&self.3)
                        .finish()
                }
            }
        )*};
    }
    vector_quad! {
        float32x4x4_t: float32x4_t;
        float64x2x4_t: float64x2_t;
    }

    /// Lane-wise unary and binary operations: one loop each.
    macro_rules! lanes {
        ($n:expr, $out:ident, |$i:ident| $body:expr) => {{
            let mut out = [0; $n];
            let mut $i = 0;
            while $i < $n { out[$i] = $body; $i += 1; }
            $out(out)
        }};
    }

    macro_rules! lanes_f32 {
        ($n:expr, $out:ident, |$i:ident| $body:expr) => {{
            let mut out = [0.0f32; $n];
            let mut $i = 0;
            while $i < $n { out[$i] = $body; $i += 1; }
            $out(out)
        }};
    }

    pub fn vdup_n_u8(value: u8) -> uint8x8_t { uint8x8_t([value; 8]) }
    pub fn vdupq_n_u8(value: u8) -> uint8x16_t { uint8x16_t([value; 16]) }
    pub fn vdupq_n_s16(value: i16) -> int16x8_t { int16x8_t([value; 8]) }

    /// Reads 8 bytes. `ptr` need not be aligned.
    pub unsafe fn vld1_u8(ptr: *const u8) -> uint8x8_t {
        uint8x8_t(unsafe { crate::ptr::read_unaligned(ptr as *const [u8; 8]) })
    }
    /// Reads 16 bytes. `ptr` need not be aligned.
    pub unsafe fn vld1q_u8(ptr: *const u8) -> uint8x16_t {
        uint8x16_t(unsafe { crate::ptr::read_unaligned(ptr as *const [u8; 16]) })
    }
    /// Writes 8 bytes. `ptr` need not be aligned.
    pub unsafe fn vst1_u8(ptr: *mut u8, value: uint8x8_t) {
        unsafe { crate::ptr::write_unaligned(ptr as *mut [u8; 8], value.0) }
    }

    pub fn vceq_u8(a: uint8x8_t, b: uint8x8_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| if a.0[i] == b.0[i] { 0xff } else { 0 })
    }
    pub fn vceqq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] == b.0[i] { 0xff } else { 0 })
    }
    /// All ones in each lane that is negative.
    pub fn vcltz_s8(a: int8x8_t) -> uint8x8_t { lanes!(8, uint8x8_t, |i| if a.0[i] < 0 { 0xff } else { 0 }) }
    /// All ones in each lane that is zero or positive.
    pub fn vcgez_s8(a: int8x8_t) -> uint8x8_t { lanes!(8, uint8x8_t, |i| if a.0[i] >= 0 { 0xff } else { 0 }) }

    pub fn vorr_u8(a: uint8x8_t, b: uint8x8_t) -> uint8x8_t { lanes!(8, uint8x8_t, |i| a.0[i] | b.0[i]) }
    pub fn vorrq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t { lanes!(16, uint8x16_t, |i| a.0[i] | b.0[i]) }
    pub fn vandq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t { lanes!(16, uint8x16_t, |i| a.0[i] & b.0[i]) }

    /// Pairwise maximum: the low half takes adjacent pairs of `a`, the high half adjacent pairs of `b`.
    pub fn vpmaxq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| {
            let from = if i < 8 { &a.0 } else { &b.0 };
            let (x, y) = (from[(i % 8) * 2], from[(i % 8) * 2 + 1]);
            if x < y { y } else { x }
        })
    }

    // Reinterpretations keep the bytes as they sit in memory.
    pub fn vreinterpret_s8_u8(a: uint8x8_t) -> int8x8_t { lanes!(8, int8x8_t, |i| a.0[i] as i8) }
    pub fn vreinterpret_u64_u8(a: uint8x8_t) -> uint64x1_t { uint64x1_t([u64::from_ne_bytes(a.0)]) }
    pub fn vreinterpretq_u16_u8(a: uint8x16_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| u16::from_ne_bytes([a.0[i * 2], a.0[i * 2 + 1]]))
    }
    pub fn vreinterpretq_u64_u8(a: uint8x16_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| {
            let b = &a.0;
            let at = i * 8;
            u64::from_ne_bytes([b[at], b[at + 1], b[at + 2], b[at + 3], b[at + 4], b[at + 5], b[at + 6], b[at + 7]])
        })
    }

    /// Each 16-bit lane shifted right by `N` and narrowed to its low 8 bits. Called as `vshrn_n_u16::<N>(a)` or `vshrn_n_u16(a, N)`.
    #[rustc_legacy_const_generics(1)]
    pub unsafe fn vshrn_n_u16<const N: i32>(a: uint16x8_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| (a.0[i] >> (N as u16)) as u8)
    }
    /// Called as `vget_lane_u64::<LANE>(v)` or `vget_lane_u64(v, LANE)`.
    #[rustc_legacy_const_generics(1)]
    pub unsafe fn vget_lane_u64<const LANE: i32>(v: uint64x1_t) -> u64 { v.0[LANE as usize] }
    /// Called as `vgetq_lane_u64::<LANE>(v)` or `vgetq_lane_u64(v, LANE)`.
    #[rustc_legacy_const_generics(1)]
    pub unsafe fn vgetq_lane_u64<const LANE: i32>(v: uint64x2_t) -> u64 { v.0[LANE as usize] }

    pub fn vaddl_u8(a: uint8x8_t, b: uint8x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| (a.0[i] as u16) + (b.0[i] as u16))
    }
    pub fn vaddq_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i].wrapping_add(b.0[i]))
    }
    pub fn vmull_u8(a: uint8x8_t, b: uint8x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| (a.0[i] as u16) * (b.0[i] as u16))
    }
    pub fn vmlal_u8(a: uint16x8_t, b: uint8x8_t, c: uint8x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| a.0[i].wrapping_add((b.0[i] as u16) * (c.0[i] as u16)))
    }
    pub fn vmlaq_n_s16(a: int16x8_t, b: int16x8_t, c: i16) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i].wrapping_add(b.0[i].wrapping_mul(c)))
    }
    pub fn vmlsq_n_s16(a: int16x8_t, b: int16x8_t, c: i16) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i].wrapping_sub(b.0[i].wrapping_mul(c)))
    }
    pub fn vqmovun_s16(a: int16x8_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| if a.0[i] <= 0 { 0 } else if a.0[i] >= 255 { 255 } else { a.0[i] as u8 })
    }
    pub fn vreinterpretq_s16_u16(a: uint16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i] as i16)
    }
    pub fn vrhadd_u8(a: uint8x8_t, b: uint8x8_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| (((a.0[i] as u16) + (b.0[i] as u16) + 1) >> 1) as u8)
    }
    pub unsafe fn vrshrn_n_u16(a: uint16x8_t, n: i32) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| (((a.0[i] as u32) + (1u32 << ((n - 1) as u32))) >> (n as u32)) as u8)
    }
    pub unsafe fn vshrq_n_s16(a: int16x8_t, n: i32) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i] >> (n as i16))
    }

    pub unsafe fn veorq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| a.0[i] ^ b.0[i])
    }
    pub unsafe fn vmovq_n_u8(value: u8) -> uint8x16_t {
        uint8x16_t([value; 16])
    }
    pub unsafe fn vqsubq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] > b.0[i] { a.0[i] - b.0[i] } else { 0 })
    }
    pub unsafe fn vqtbl1q_u8(t: uint8x16_t, idx: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| {
            let j = idx.0[i] as usize;
            if j < 16 { t.0[j] } else { 0 }
        })
    }
    pub unsafe fn vmaxvq_u8(a: uint8x16_t) -> u8 {
        let mut m = 0u8;
        let mut i = 0;
        while i < 16 {
            if a.0[i] > m { m = a.0[i]; }
            i += 1;
        }
        m
    }
    #[rustc_legacy_const_generics(1)]
    pub unsafe fn vshrq_n_u8<const N: i32>(a: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| a.0[i] >> (N as u32))
    }
    /// Each lane is all ones where `a & b` is not zero there, zero elsewhere.
    pub unsafe fn vtstq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] & b.0[i] != 0 { 0xff } else { 0 })
    }
    pub unsafe fn vmvnq_u8(a: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| !a.0[i])
    }
    /// Table lookup that keeps the lane of `a` where the index is out of range.
    pub unsafe fn vqtbx1q_u8(a: uint8x16_t, t: uint8x16_t, idx: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| {
            let j = idx.0[i] as usize;
            if j < 16 { t.0[j] } else { a.0[i] }
        })
    }
    pub unsafe fn vcgeq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] >= b.0[i] { 0xff } else { 0 })
    }
    /// Adds neighbouring lanes: the low half of the result from `a`, the high half from `b`.
    pub unsafe fn vpaddq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| {
            let (src, k) = if i < 8 { (&a, i) } else { (&b, i - 8) };
            src.0[2 * k].wrapping_add(src.0[2 * k + 1])
        })
    }
    /// `N` is the lane of `a` the result starts at, 0 to 15, as the instruction's immediate.
    #[rustc_legacy_const_generics(2)]
    pub unsafe fn vextq_u8<const N: i32>(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| {
            let k = (N as usize) + i;
            if k < 16 { a.0[k] } else { b.0[k - 16] }
        })
    }
    pub unsafe fn vsubq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| a.0[i].wrapping_sub(b.0[i]))
    }
    pub unsafe fn vcleq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] <= b.0[i] { 0xff } else { 0 })
    }
    /// `a & !b`.
    pub unsafe fn vbicq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| a.0[i] & !b.0[i])
    }
    /// The 64-bit polynomial lane and its 128-bit product, as in `core::arch::aarch64`.
    pub type p64 = u64;
    pub type p128 = u128;
    pub type poly64_t = u64;
    pub type poly128_t = u128;
    /// Carry-less (GF(2)) multiplication of two 64-bit polynomials.
    pub fn vmull_p64(a: p64, b: p64) -> p128 {
        let mut product: u128 = 0;
        let mut bit = 0;
        while bit < 64 {
            if (b >> bit) & 1 != 0 { product ^= (a as u128) << bit; }
            bit += 1;
        }
        product
    }

    // f32 NEON operations
    pub fn vdupq_n_f32(value: f32) -> float32x4_t { float32x4_t([value; 4]) }
    pub fn vdup_n_f32(value: f32) -> float32x2_t { float32x2_t([value; 2]) }
    pub fn vdup_lane_f32(a: float32x2_t, lane: i32) -> float32x2_t {
        float32x2_t([a.0[lane as usize]; 2])
    }
    pub fn vdupq_lane_f32(a: float32x2_t, lane: i32) -> float32x4_t {
        float32x4_t([a.0[lane as usize]; 4])
    }

    pub unsafe fn vld1q_f32(ptr: *const f32) -> float32x4_t {
        unsafe {
            float32x4_t([
                crate::ptr::read_unaligned(ptr),
                crate::ptr::read_unaligned(ptr.add(1)),
                crate::ptr::read_unaligned(ptr.add(2)),
                crate::ptr::read_unaligned(ptr.add(3)),
            ])
        }
    }
    pub unsafe fn vld1_f32(ptr: *const f32) -> float32x2_t {
        unsafe {
            float32x2_t([
                crate::ptr::read_unaligned(ptr),
                crate::ptr::read_unaligned(ptr.add(1)),
            ])
        }
    }
    pub unsafe fn vld1_dup_f32(ptr: *const f32) -> float32x2_t {
        let v = unsafe { crate::ptr::read_unaligned(ptr) };
        float32x2_t([v; 2])
    }
    pub unsafe fn vld1q_dup_f32(ptr: *const f32) -> float32x4_t {
        let v = unsafe { crate::ptr::read_unaligned(ptr) };
        float32x4_t([v; 4])
    }
    pub unsafe fn vld2q_f32(ptr: *const f32) -> float32x4x2_t {
        unsafe {
            float32x4x2_t(
                float32x4_t([
                    crate::ptr::read_unaligned(ptr),
                    crate::ptr::read_unaligned(ptr.add(2)),
                    crate::ptr::read_unaligned(ptr.add(4)),
                    crate::ptr::read_unaligned(ptr.add(6)),
                ]),
                float32x4_t([
                    crate::ptr::read_unaligned(ptr.add(1)),
                    crate::ptr::read_unaligned(ptr.add(3)),
                    crate::ptr::read_unaligned(ptr.add(5)),
                    crate::ptr::read_unaligned(ptr.add(7)),
                ]),
            )
        }
    }
    pub unsafe fn vst1q_f32(ptr: *mut f32, value: float32x4_t) {
        unsafe {
            crate::ptr::write_unaligned(ptr, value.0[0]);
            crate::ptr::write_unaligned(ptr.add(1), value.0[1]);
            crate::ptr::write_unaligned(ptr.add(2), value.0[2]);
            crate::ptr::write_unaligned(ptr.add(3), value.0[3]);
        }
    }
    pub unsafe fn vst1_f32(ptr: *mut f32, value: float32x2_t) {
        unsafe {
            crate::ptr::write_unaligned(ptr, value.0[0]);
            crate::ptr::write_unaligned(ptr.add(1), value.0[1]);
        }
    }

    pub fn vaddq_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| a.0[i] + b.0[i])
    }
    pub fn vadd_f32(a: float32x2_t, b: float32x2_t) -> float32x2_t {
        lanes_f32!(2, float32x2_t, |i| a.0[i] + b.0[i])
    }
    pub fn vsubq_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| a.0[i] - b.0[i])
    }
    pub fn vsub_f32(a: float32x2_t, b: float32x2_t) -> float32x2_t {
        lanes_f32!(2, float32x2_t, |i| a.0[i] - b.0[i])
    }
    pub fn vmulq_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| a.0[i] * b.0[i])
    }
    pub fn vmul_f32(a: float32x2_t, b: float32x2_t) -> float32x2_t {
        lanes_f32!(2, float32x2_t, |i| a.0[i] * b.0[i])
    }
    pub fn vmulq_n_f32(a: float32x4_t, b: f32) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| a.0[i] * b)
    }
    pub fn vmul_n_f32(a: float32x2_t, b: f32) -> float32x2_t {
        lanes_f32!(2, float32x2_t, |i| a.0[i] * b)
    }
    pub fn vfmaq_f32(a: float32x4_t, b: float32x4_t, c: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| a.0[i] + b.0[i] * c.0[i])
    }
    pub fn vfmsq_f32(a: float32x4_t, b: float32x4_t, c: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| a.0[i] - b.0[i] * c.0[i])
    }
    pub fn vfmaq_lane_f32(a: float32x4_t, b: float32x4_t, v: float32x2_t, lane: i32) -> float32x4_t {
        let s = v.0[lane as usize];
        lanes_f32!(4, float32x4_t, |i| a.0[i] + b.0[i] * s)
    }
    pub fn vfmaq_n_f32(a: float32x4_t, b: float32x4_t, c: f32) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| a.0[i] + b.0[i] * c)
    }
    pub fn vabsq_f32(a: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| f32::from_bits(a.0[i].to_bits() & 0x7fff_ffff))
    }
    pub fn vnegq_f32(a: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| -a.0[i])
    }
    pub fn vneg_f32(a: float32x2_t) -> float32x2_t {
        lanes_f32!(2, float32x2_t, |i| -a.0[i])
    }
    pub fn vpaddq_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        float32x4_t([a.0[0] + a.0[1], a.0[2] + a.0[3], b.0[0] + b.0[1], b.0[2] + b.0[3]])
    }
    pub fn vpadd_f32(a: float32x2_t, b: float32x2_t) -> float32x2_t {
        float32x2_t([a.0[0] + a.0[1], b.0[0] + b.0[1]])
    }
    pub fn vaddvq_f32(a: float32x4_t) -> f32 {
        (a.0[0] + a.0[1]) + (a.0[2] + a.0[3])
    }
    pub fn vgetq_lane_f32(v: float32x4_t, lane: i32) -> f32 { v.0[lane as usize] }
    pub fn vget_lane_f32(v: float32x2_t, lane: i32) -> f32 { v.0[lane as usize] }
    pub fn vsetq_lane_f32(a: f32, mut v: float32x4_t, lane: i32) -> float32x4_t {
        v.0[lane as usize] = a;
        v
    }
    pub fn vset_lane_f32(a: f32, mut v: float32x2_t, lane: i32) -> float32x2_t {
        v.0[lane as usize] = a;
        v
    }
    pub fn vextq_f32(a: float32x4_t, b: float32x4_t, n: i32) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| {
            let k = (n as usize) + i;
            if k < 4 { a.0[k] } else { b.0[k - 4] }
        })
    }
    pub fn vext_f32(a: float32x2_t, b: float32x2_t, n: i32) -> float32x2_t {
        lanes_f32!(2, float32x2_t, |i| {
            let k = (n as usize) + i;
            if k < 2 { a.0[k] } else { b.0[k - 2] }
        })
    }
    pub fn vrev64q_f32(a: float32x4_t) -> float32x4_t {
        float32x4_t([a.0[1], a.0[0], a.0[3], a.0[2]])
    }
    pub fn vget_low_f32(a: float32x4_t) -> float32x2_t { float32x2_t([a.0[0], a.0[1]]) }
    pub fn vget_high_f32(a: float32x4_t) -> float32x2_t { float32x2_t([a.0[2], a.0[3]]) }
    pub fn vcombine_f32(a: float32x2_t, b: float32x2_t) -> float32x4_t {
        float32x4_t([a.0[0], a.0[1], b.0[0], b.0[1]])
    }
    pub fn vtrnq_f32(a: float32x4_t, b: float32x4_t) -> float32x4x2_t {
        float32x4x2_t(
            float32x4_t([a.0[0], b.0[0], a.0[2], b.0[2]]),
            float32x4_t([a.0[1], b.0[1], a.0[3], b.0[3]]),
        )
    }
    pub fn vuzpq_f32(a: float32x4_t, b: float32x4_t) -> float32x4x2_t {
        float32x4x2_t(
            float32x4_t([a.0[0], a.0[2], b.0[0], b.0[2]]),
            float32x4_t([a.0[1], a.0[3], b.0[1], b.0[3]]),
        )
    }
    pub fn vzipq_f32(a: float32x4_t, b: float32x4_t) -> float32x4x2_t {
        float32x4x2_t(
            float32x4_t([a.0[0], b.0[0], a.0[1], b.0[1]]),
            float32x4_t([a.0[2], b.0[2], a.0[3], b.0[3]]),
        )
    }
    pub fn vmaxq_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| if a.0[i] >= b.0[i] { a.0[i] } else { b.0[i] })
    }
    pub fn vminq_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| if a.0[i] <= b.0[i] { a.0[i] } else { b.0[i] })
    }

    // Integer and conversion NEON operations
    pub fn vcvtq_f32_s32(a: int32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| a.0[i] as f32)
    }
    pub fn vcvtq_s32_f32(a: float32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i] as i32)
    }

    pub unsafe fn vld1q_s32(ptr: *const i32) -> int32x4_t {
        unsafe {
            int32x4_t([
                crate::ptr::read_unaligned(ptr),
                crate::ptr::read_unaligned(ptr.add(1)),
                crate::ptr::read_unaligned(ptr.add(2)),
                crate::ptr::read_unaligned(ptr.add(3)),
            ])
        }
    }
    pub unsafe fn vld1_s32(ptr: *const i32) -> int32x2_t {
        unsafe {
            int32x2_t([
                crate::ptr::read_unaligned(ptr),
                crate::ptr::read_unaligned(ptr.add(1)),
            ])
        }
    }
    pub unsafe fn vst1q_s32(ptr: *mut i32, value: int32x4_t) {
        unsafe {
            crate::ptr::write_unaligned(ptr, value.0[0]);
            crate::ptr::write_unaligned(ptr.add(1), value.0[1]);
            crate::ptr::write_unaligned(ptr.add(2), value.0[2]);
            crate::ptr::write_unaligned(ptr.add(3), value.0[3]);
        }
    }
    pub unsafe fn vst1_s32(ptr: *mut i32, value: int32x2_t) {
        unsafe {
            crate::ptr::write_unaligned(ptr, value.0[0]);
            crate::ptr::write_unaligned(ptr.add(1), value.0[1]);
        }
    }
    pub unsafe fn vst1q_lane_s32(ptr: *mut i32, value: int32x4_t, lane: i32) {
        unsafe { crate::ptr::write_unaligned(ptr, value.0[lane as usize]) }
    }
    pub unsafe fn vld1q_s16(ptr: *const i16) -> int16x8_t {
        unsafe {
            int16x8_t([
                crate::ptr::read_unaligned(ptr),
                crate::ptr::read_unaligned(ptr.add(1)),
                crate::ptr::read_unaligned(ptr.add(2)),
                crate::ptr::read_unaligned(ptr.add(3)),
                crate::ptr::read_unaligned(ptr.add(4)),
                crate::ptr::read_unaligned(ptr.add(5)),
                crate::ptr::read_unaligned(ptr.add(6)),
                crate::ptr::read_unaligned(ptr.add(7)),
            ])
        }
    }
    pub unsafe fn vld1_s16(ptr: *const i16) -> int16x4_t {
        unsafe {
            int16x4_t([
                crate::ptr::read_unaligned(ptr),
                crate::ptr::read_unaligned(ptr.add(1)),
                crate::ptr::read_unaligned(ptr.add(2)),
                crate::ptr::read_unaligned(ptr.add(3)),
            ])
        }
    }
    pub unsafe fn vld1_dup_s16(ptr: *const i16) -> int16x4_t {
        let v = unsafe { crate::ptr::read_unaligned(ptr) };
        int16x4_t([v; 4])
    }
    pub unsafe fn vst1_s16(ptr: *mut i16, value: int16x4_t) {
        unsafe {
            crate::ptr::write_unaligned(ptr, value.0[0]);
            crate::ptr::write_unaligned(ptr.add(1), value.0[1]);
            crate::ptr::write_unaligned(ptr.add(2), value.0[2]);
            crate::ptr::write_unaligned(ptr.add(3), value.0[3]);
        }
    }

    pub fn vdupq_n_s32(value: i32) -> int32x4_t { int32x4_t([value; 4]) }
    pub fn vdup_n_s32(value: i32) -> int32x2_t { int32x2_t([value; 2]) }
    pub fn vdupq_n_u32(value: u32) -> uint32x4_t { uint32x4_t([value; 4]) }
    pub fn vdup_n_u32(value: u32) -> uint32x2_t { uint32x2_t([value; 2]) }

    pub fn vorrq_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i] | b.0[i])
    }
    pub fn vandq_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i] & b.0[i])
    }
    pub fn veorq_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i] ^ b.0[i])
    }
    pub fn vextq_s32(a: int32x4_t, b: int32x4_t, n: i32) -> int32x4_t {
        lanes!(4, int32x4_t, |i| {
            let k = (n as usize) + i;
            if k < 4 { a.0[k] } else { b.0[k - 4] }
        })
    }
    pub fn vextq_s16(a: int16x8_t, b: int16x8_t, n: i32) -> int16x8_t {
        lanes!(8, int16x8_t, |i| {
            let k = (n as usize) + i;
            if k < 8 { a.0[k] } else { b.0[k - 8] }
        })
    }

    pub fn vgetq_lane_s32(v: int32x4_t, lane: i32) -> i32 { v.0[lane as usize] }
    pub fn vget_lane_s32(v: int32x2_t, lane: i32) -> i32 { v.0[lane as usize] }
    pub fn vrev64q_s32(a: int32x4_t) -> int32x4_t {
        int32x4_t([a.0[1], a.0[0], a.0[3], a.0[2]])
    }
    pub fn vcombine_s32(a: int32x2_t, b: int32x2_t) -> int32x4_t {
        int32x4_t([a.0[0], a.0[1], b.0[0], b.0[1]])
    }
    pub fn vget_high_s32(a: int32x4_t) -> int32x2_t { int32x2_t([a.0[2], a.0[3]]) }
    pub fn vget_low_s32(a: int32x4_t) -> int32x2_t { int32x2_t([a.0[0], a.0[1]]) }
    pub fn vget_low_s16(a: int16x8_t) -> int16x4_t {
        int16x4_t([a.0[0], a.0[1], a.0[2], a.0[3]])
    }
    pub fn vget_high_s16(a: int16x8_t) -> int16x4_t {
        int16x4_t([a.0[4], a.0[5], a.0[6], a.0[7]])
    }

    pub fn vmovl_s16(a: int16x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i] as i32)
    }
    pub fn vmull_s16(a: int16x4_t, b: int16x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| (a.0[i] as i32) * (b.0[i] as i32))
    }
    pub fn vmull_s32(a: int32x2_t, b: int32x2_t) -> int64x2_t {
        lanes!(2, int64x2_t, |i| (a.0[i] as i64) * (b.0[i] as i64))
    }
    pub fn vmlal_s16(a: int32x4_t, b: int16x4_t, c: int16x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i].wrapping_add((b.0[i] as i32) * (c.0[i] as i32)))
    }
    pub fn vmlal_high_s16(a: int32x4_t, b: int16x8_t, c: int16x8_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i].wrapping_add((b.0[i + 4] as i32) * (c.0[i + 4] as i32)))
    }
    pub fn vshll_n_s16(a: int16x4_t, n: i32) -> int32x4_t {
        lanes!(4, int32x4_t, |i| (a.0[i] as i32) << (n as u32))
    }
    pub fn vshrn_n_s64(a: int64x2_t, n: i32) -> int32x2_t {
        lanes!(2, int32x2_t, |i| (a.0[i] >> (n as u32)) as i32)
    }
    pub fn vqshrn_n_s32(a: int32x4_t, n: i32) -> int16x4_t {
        lanes!(4, int16x4_t, |i| {
            let v = a.0[i] >> (n as u32);
            if v < i16::MIN as i32 {
                i16::MIN
            } else if v > i16::MAX as i32 {
                i16::MAX
            } else {
                v as i16
            }
        })
    }
    pub fn vshr_n_u32(a: uint32x2_t, n: i32) -> uint32x2_t {
        lanes!(2, uint32x2_t, |i| a.0[i] >> (n as u32))
    }
    pub fn vshl_n_s32(a: int32x2_t, n: i32) -> int32x2_t {
        lanes!(2, int32x2_t, |i| a.0[i].wrapping_shl(n as u32))
    }
    pub fn vshr_n_s32(a: int32x2_t, n: i32) -> int32x2_t {
        lanes!(2, int32x2_t, |i| a.0[i] >> (n as u32))
    }
    pub fn vshlq_u32(a: uint32x4_t, b: int32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| {
            let s = b.0[i] as i8 as i32;
            if s >= 32 || s <= -32 {
                0
            } else if s >= 0 {
                a.0[i] << (s as u32)
            } else {
                a.0[i] >> ((-s) as u32)
            }
        })
    }
    pub fn vshrq_n_s32(a: int32x4_t, n: i32) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i] >> (n as u32))
    }
    pub fn vshlq_n_s32(a: int32x4_t, n: i32) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i].wrapping_shl(n as u32))
    }
    pub fn vrsraq_n_s32(a: int32x4_t, b: int32x4_t, n: i32) -> int32x4_t {
        lanes!(4, int32x4_t, |i| {
            let r = ((b.0[i] as i64) + (1i64 << ((n - 1) as u32))) >> (n as u32);
            a.0[i].wrapping_add(r as i32)
        })
    }

    pub fn vaddq_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i].wrapping_add(b.0[i]))
    }
    pub fn vadd_s32(a: int32x2_t, b: int32x2_t) -> int32x2_t {
        lanes!(2, int32x2_t, |i| a.0[i].wrapping_add(b.0[i]))
    }
    pub fn vsubq_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i].wrapping_sub(b.0[i]))
    }
    pub fn vneg_s32(a: int32x2_t) -> int32x2_t {
        lanes!(2, int32x2_t, |i| a.0[i].wrapping_neg())
    }
    pub fn vnegq_s32(a: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i].wrapping_neg())
    }
    pub fn vpaddq_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        int32x4_t([
            a.0[0].wrapping_add(a.0[1]),
            a.0[2].wrapping_add(a.0[3]),
            b.0[0].wrapping_add(b.0[1]),
            b.0[2].wrapping_add(b.0[3]),
        ])
    }
    pub fn vpaddlq_s32(a: int32x4_t) -> int64x2_t {
        int64x2_t([(a.0[0] as i64) + (a.0[1] as i64), (a.0[2] as i64) + (a.0[3] as i64)])
    }
    pub fn vaddvq_s32(a: int32x4_t) -> i32 {
        a.0[0].wrapping_add(a.0[1]).wrapping_add(a.0[2]).wrapping_add(a.0[3])
    }
    pub fn vaddvq_u32(a: uint32x4_t) -> u32 {
        a.0[0].wrapping_add(a.0[1]).wrapping_add(a.0[2]).wrapping_add(a.0[3])
    }
    pub fn vaddvq_s64(a: int64x2_t) -> i64 {
        a.0[0].wrapping_add(a.0[1])
    }
    pub fn vaddq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| a.0[i].wrapping_add(b.0[i]))
    }

    pub fn vreinterpretq_u32_s32(a: int32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| a.0[i] as u32)
    }
    pub fn vreinterpretq_s32_u32(a: uint32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i] as i32)
    }
    pub fn vreinterpret_s32_u32(a: uint32x2_t) -> int32x2_t {
        lanes!(2, int32x2_t, |i| a.0[i] as i32)
    }
    pub fn vreinterpret_u32_s32(a: int32x2_t) -> uint32x2_t {
        lanes!(2, uint32x2_t, |i| a.0[i] as u32)
    }

    pub fn vzip_s32(a: int32x2_t, b: int32x2_t) -> int32x2x2_t {
        int32x2x2_t(int32x2_t([a.0[0], b.0[0]]), int32x2_t([a.0[1], b.0[1]]))
    }
    pub fn vtrn_s32(a: int32x2_t, b: int32x2_t) -> int32x2x2_t {
        int32x2x2_t(int32x2_t([a.0[0], b.0[0]]), int32x2_t([a.0[1], b.0[1]]))
    }
    pub fn vqdmulhq_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| {
            if a.0[i] == i32::MIN && b.0[i] == i32::MIN {
                i32::MAX
            } else {
                (((a.0[i] as i64) * (b.0[i] as i64)) >> 31) as i32
            }
        })
    }
    pub fn vqdmulhq_lane_s32(a: int32x4_t, v: int32x2_t, lane: i32) -> int32x4_t {
        let b = v.0[lane as usize];
        lanes!(4, int32x4_t, |i| {
            if a.0[i] == i32::MIN && b == i32::MIN {
                i32::MAX
            } else {
                (((a.0[i] as i64) * (b as i64)) >> 31) as i32
            }
        })
    }

    pub fn vcltq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] < b.0[i] { 0xff } else { 0 })
    }
    pub fn vcgtq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] > b.0[i] { 0xff } else { 0 })
    }
    pub fn vminvq_u8(a: uint8x16_t) -> u8 {
        let mut min = a.0[0];
        let mut i = 1;
        while i < 16 {
            if a.0[i] < min {
                min = a.0[i];
            }
            i += 1;
        }
        min
    }
    pub fn vbslq_u8(a: uint8x16_t, b: uint8x16_t, c: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| (b.0[i] & a.0[i]) | (c.0[i] & !a.0[i]))
    }
    pub fn vcombine_u8(low: uint8x8_t, high: uint8x8_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if i < 8 { low.0[i] } else { high.0[i - 8] })
    }
    pub fn vcreate_u8(a: u64) -> uint8x8_t {
        uint8x8_t(a.to_le_bytes())
    }
    pub fn vpaddlq_u8(a: uint8x16_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| (a.0[2 * i] as u16) + (a.0[2 * i + 1] as u16))
    }
    pub fn vpaddlq_u16(a: uint16x8_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| (a.0[2 * i] as u32) + (a.0[2 * i + 1] as u32))
    }
    pub fn vpaddlq_u32(a: uint32x4_t) -> uint64x2_t {
        uint64x2_t([
            (a.0[0] as u64) + (a.0[1] as u64),
            (a.0[2] as u64) + (a.0[3] as u64),
        ])
    }

    pub unsafe fn vld1q_f32_x2(ptr: *const f32) -> float32x4x2_t {
        unsafe { float32x4x2_t(vld1q_f32(ptr), vld1q_f32(ptr.add(4))) }
    }

    pub unsafe fn vld1q_f32_x3(ptr: *const f32) -> float32x4x3_t {
        unsafe { float32x4x3_t(vld1q_f32(ptr), vld1q_f32(ptr.add(4)), vld1q_f32(ptr.add(8))) }
    }

    pub unsafe fn vld1q_f32_x4(ptr: *const f32) -> float32x4x4_t {
        unsafe {
            float32x4x4_t(
                vld1q_f32(ptr),
                vld1q_f32(ptr.add(4)),
                vld1q_f32(ptr.add(8)),
                vld1q_f32(ptr.add(12)),
            )
        }
    }

    pub fn vfmaq_laneq_f32<const LANE: i32>(
        a: float32x4_t,
        b: float32x4_t,
        v: float32x4_t,
    ) -> float32x4_t {
        let s = v.0[LANE as usize];
        lanes_f32!(4, float32x4_t, |i| a.0[i] + b.0[i] * s)
    }

    pub fn vdupq_n_f64(value: f64) -> float64x2_t {
        float64x2_t([value, value])
    }

    pub unsafe fn vld1q_f64(ptr: *const f64) -> float64x2_t {
        unsafe { float64x2_t([*ptr, *ptr.add(1)]) }
    }

    pub unsafe fn vld1q_f64_x2(ptr: *const f64) -> float64x2x2_t {
        unsafe { float64x2x2_t(vld1q_f64(ptr), vld1q_f64(ptr.add(2))) }
    }

    pub unsafe fn vld1q_f64_x3(ptr: *const f64) -> float64x2x3_t {
        unsafe { float64x2x3_t(vld1q_f64(ptr), vld1q_f64(ptr.add(2)), vld1q_f64(ptr.add(4))) }
    }

    pub unsafe fn vld1q_f64_x4(ptr: *const f64) -> float64x2x4_t {
        unsafe {
            float64x2x4_t(
                vld1q_f64(ptr),
                vld1q_f64(ptr.add(2)),
                vld1q_f64(ptr.add(4)),
                vld1q_f64(ptr.add(6)),
            )
        }
    }

    pub unsafe fn vst1q_f64(ptr: *mut f64, value: float64x2_t) {
        unsafe {
            *ptr = value.0[0];
            *ptr.add(1) = value.0[1];
        }
    }

    pub fn vaddq_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        float64x2_t([a.0[0] + b.0[0], a.0[1] + b.0[1]])
    }

    pub fn vsubq_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        float64x2_t([a.0[0] - b.0[0], a.0[1] - b.0[1]])
    }

    pub fn vmulq_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        float64x2_t([a.0[0] * b.0[0], a.0[1] * b.0[1]])
    }

    pub fn vfmaq_f64(a: float64x2_t, b: float64x2_t, c: float64x2_t) -> float64x2_t {
        float64x2_t([a.0[0] + b.0[0] * c.0[0], a.0[1] + b.0[1] * c.0[1]])
    }

    pub fn vfmaq_laneq_f64<const LANE: i32>(
        a: float64x2_t,
        b: float64x2_t,
        v: float64x2_t,
    ) -> float64x2_t {
        let s = v.0[LANE as usize];
        float64x2_t([a.0[0] + b.0[0] * s, a.0[1] + b.0[1] * s])
    }
}
