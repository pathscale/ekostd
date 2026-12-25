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
    impl Clone for __m128i {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl crate::fmt::Debug for __m128i {
        fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
            crate::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl Copy for __m256i {}
    impl Clone for __m256i {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl crate::fmt::Debug for __m256i {
        fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
            crate::fmt::Debug::fmt(&self.0, f)
        }
    }

    // A vector's bytes are its memory, so a byte view is the same 16 or 32 bytes reinterpreted.
    fn bytes128(a: __m128i) -> [i8; 16] {
        unsafe { crate::mem::transmute::<__m128i, [i8; 16]>(a) }
    }
    fn from_bytes128(b: [i8; 16]) -> __m128i {
        unsafe { crate::mem::transmute::<[i8; 16], __m128i>(b) }
    }
    fn bytes256(a: __m256i) -> [i8; 32] {
        unsafe { crate::mem::transmute::<__m256i, [i8; 32]>(a) }
    }
    fn from_bytes256(b: [i8; 32]) -> __m256i {
        unsafe { crate::mem::transmute::<[i8; 32], __m256i>(b) }
    }

    /// One loop over the bytes: byte `i` of the result is `$body`.
    macro_rules! byte_lanes {
        ($n:expr, |$i:ident| $body:expr) => {{
            let mut out = [0i8; $n];
            let mut $i = 0;
            while $i < $n {
                out[$i] = $body;
                $i += 1;
            }
            out
        }};
    }

    // SSE2: 128 bits.

    /// Sixteen copies of `a`.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_set1_epi8(a: i8) -> __m128i {
        from_bytes128([a; 16])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_setzero_si128() -> __m128i {
        __m128i([0; 2])
    }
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
    #[inline(always)]
    #[target_feature(enable = "sse2")]
    pub fn _mm_movemask_epi8(a: __m128i) -> i32 {
        let mask: i32;
        unsafe {
            crate::arch::asm!(
                "movdqu {x}, [{a}]",
                "pmovmskb {r:e}, {x}",
                a = in(reg) a.0.as_ptr(),
                x = out(xmm_reg) _,
                r = out(reg) mask,
                options(nostack, preserves_flags),
            );
        }
        mask
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_and_si128(a: __m128i, b: __m128i) -> __m128i {
        __m128i([a.0[0] & b.0[0], a.0[1] & b.0[1]])
    }
    /// `!a & b`.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_andnot_si128(a: __m128i, b: __m128i) -> __m128i {
        __m128i([!a.0[0] & b.0[0], !a.0[1] & b.0[1]])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_or_si128(a: __m128i, b: __m128i) -> __m128i {
        __m128i([a.0[0] | b.0[0], a.0[1] | b.0[1]])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_xor_si128(a: __m128i, b: __m128i) -> __m128i {
        __m128i([a.0[0] ^ b.0[0], a.0[1] ^ b.0[1]])
    }
    /// The low 32 bits.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cvtsi128_si32(a: __m128i) -> i32 {
        a.0[0] as i32
    }
    /// The low 64 bits.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cvtsi128_si64(a: __m128i) -> i64 {
        a.0[0]
    }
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
    #[rustc_legacy_const_generics(1)]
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
            let byte = if value < 0 {
                0u8
            } else if value > 255 {
                255u8
            } else {
                value as u8
            };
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
    pub fn _mm256_set1_epi8(a: i8) -> __m256i {
        from_bytes256([a; 32])
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_setzero_si256() -> __m256i {
        __m256i([0; 4])
    }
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
            if a[i] < 0 {
                mask = mask | (1i32 << (i as u32));
            }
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
    #[derive(
        crate::clone::Clone,
        crate::marker::Copy,
        crate::cmp::PartialEq,
        crate::cmp::Eq,
        crate::fmt::Debug,
    )]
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
    pub fn __cpuid(leaf: u32) -> CpuidResult {
        __cpuid_count(leaf, 0)
    }
    /// The 64-bit time-stamp counter (`RDTSC`): `edx` in the high half, `eax` in the low half.
    #[inline]
    pub unsafe fn _rdtsc() -> u64 {
        let eax: u32;
        let edx: u32;
        unsafe {
            crate::arch::asm!(
                "rdtsc",
                out("eax") eax,
                out("edx") edx,
                options(nomem, nostack, preserves_flags),
            );
        }
        ((edx as u64) << 32) | (eax as u64)
    }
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

    // More of what the SIMD crates in our graphs call (`ps-simdutf8` and its neighbours): the SSE2 to SSE4.1
    // siblings of the operations above, more AVX2, and AVX-512 F, BW and VBMI. Still lane by lane over plain
    // arrays. A mask is the plain integer upstream's is. An operation that takes an immediate is called
    // `f::<N>(a)` or `f(a, N)`, as upstream's is (`rustc_legacy_const_generics`).

    /// 512 bits in memory order: byte `i` is the byte a store writes at offset `i`.
    #[repr(C, align(64))]
    pub struct __m512i(pub(crate) [i64; 8]);
    impl Copy for __m512i {}
    impl Clone for __m512i {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl crate::fmt::Debug for __m512i {
        fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
            crate::fmt::Debug::fmt(&self.0, f)
        }
    }

    pub type __mmask8 = u8;
    pub type __mmask16 = u16;
    pub type __mmask32 = u32;
    pub type __mmask64 = u64;

    pub const _MM_HINT_NTA: i32 = 0;
    pub const _MM_HINT_T0: i32 = 3;
    pub const _MM_HINT_T1: i32 = 2;
    pub const _MM_HINT_T2: i32 = 1;
    pub const _MM_HINT_ET0: i32 = 7;
    pub const _MM_HINT_ET1: i32 = 6;
    pub const _XCR_XFEATURE_ENABLED_MASK: u32 = 0;

    fn bytes512(a: __m512i) -> [i8; 64] {
        unsafe { crate::mem::transmute::<__m512i, [i8; 64]>(a) }
    }
    fn from_bytes512(b: [i8; 64]) -> __m512i {
        unsafe { crate::mem::transmute::<[i8; 64], __m512i>(b) }
    }

    /// One loop over the bytes: bit `i` of the result, of type `$ty`, is set where `$cond` holds.
    macro_rules! bit_lanes {
        ($n:expr, $ty:ty, |$i:ident| $cond:expr) => {{
            let mut mask: $ty = 0;
            let mut $i = 0;
            while $i < $n {
                if $cond {
                    mask = mask | ((1 as $ty) << ($i as u32));
                }
                $i += 1;
            }
            mask
        }};
    }
    /// Whether bit `$i` of the mask `$k` is set.
    macro_rules! bit_set {
        ($k:expr, $i:expr) => {
            (($k >> ($i as u32)) & 1) != 0
        };
    }

    /// `a - b` on unsigned bytes, stopping at zero.
    fn subs_u8(a: i8, b: i8) -> i8 {
        let (a, b) = (a as u8, b as u8);
        if a > b {
            (a - b) as i8
        } else {
            0
        }
    }
    /// `a + b` on unsigned bytes, stopping at 255.
    fn adds_u8(a: i8, b: i8) -> i8 {
        let sum = (a as u8 as u32) + (b as u8 as u32);
        if sum > 255 {
            -1
        } else {
            sum as u8 as i8
        }
    }
    /// `a + b` on bytes, wrapping.
    fn add_u8(a: i8, b: i8) -> i8 {
        (((a as u8 as u32) + (b as u8 as u32)) & 0xff) as u8 as i8
    }
    /// The four 16-bit lanes of `x`, each shifted right by `imm` bits, zeros shifted in; a count above 15 gives zero.
    fn srli16_word(x: i64, imm: u32) -> i64 {
        let mut out = 0u64;
        let mut lane = 0u32;
        while lane < 4 {
            let value = ((x as u64) >> (16 * lane)) as u16;
            let shifted = if imm > 15 { 0 } else { value >> imm };
            out |= (shifted as u64) << (16 * lane);
            lane += 1;
        }
        out as i64
    }
    /// The 128-bit half of `a` and `b` that one `VPERM2I128` control nibble names: bits 1:0 pick `a` low, `a` high,
    /// `b` low or `b` high, and bit 3 gives zero.
    fn select128(a: __m256i, b: __m256i, control: i32) -> [i64; 2] {
        if (control & 8) != 0 {
            return [0, 0];
        }
        let source = if (control & 2) != 0 { b } else { a };
        let at = ((control & 1) as usize) * 2;
        [source.0[at], source.0[at + 1]]
    }

    // SSE, SSE2, SSSE3 and SSE4.1: 128 bits.

    /// A hint that the cache line at `p` will be read soon; no memory is accessed. `STRATEGY` is one of the
    /// `_MM_HINT_*` constants, and one this does not know is the `_MM_HINT_T0` hint. Called as
    /// `_mm_prefetch::<STRATEGY>(p)` or `_mm_prefetch(p, STRATEGY)`.
    #[inline]
    #[target_feature(enable = "sse")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm_prefetch<const STRATEGY: i32>(p: *const i8) {
        unsafe {
            if STRATEGY == 0 {
                crate::arch::asm!("prefetchnta [{p}]", p = in(reg) p, options(nostack, preserves_flags));
            } else if STRATEGY == 2 {
                crate::arch::asm!("prefetcht1 [{p}]", p = in(reg) p, options(nostack, preserves_flags));
            } else if STRATEGY == 1 {
                crate::arch::asm!("prefetcht2 [{p}]", p = in(reg) p, options(nostack, preserves_flags));
            } else {
                crate::arch::asm!("prefetcht0 [{p}]", p = in(reg) p, options(nostack, preserves_flags));
            }
        }
    }
    /// The sixteen bytes `e0` (lowest) to `e15` (highest).
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_setr_epi8(
        e0: i8,
        e1: i8,
        e2: i8,
        e3: i8,
        e4: i8,
        e5: i8,
        e6: i8,
        e7: i8,
        e8: i8,
        e9: i8,
        e10: i8,
        e11: i8,
        e12: i8,
        e13: i8,
        e14: i8,
        e15: i8,
    ) -> __m128i {
        from_bytes128([e0, e1, e2, e3, e4, e5, e6, e7, e8, e9, e10, e11, e12, e13, e14, e15])
    }
    /// The sixteen bytes `e15` (highest) down to `e0` (lowest).
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_set_epi8(
        e15: i8,
        e14: i8,
        e13: i8,
        e12: i8,
        e11: i8,
        e10: i8,
        e9: i8,
        e8: i8,
        e7: i8,
        e6: i8,
        e5: i8,
        e4: i8,
        e3: i8,
        e2: i8,
        e1: i8,
        e0: i8,
    ) -> __m128i {
        from_bytes128([e0, e1, e2, e3, e4, e5, e6, e7, e8, e9, e10, e11, e12, e13, e14, e15])
    }
    /// Four copies of `a`.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_set1_epi32(a: i32) -> __m128i {
        let lane = a as u32 as u64;
        let word = (lane | lane << 32) as i64;
        __m128i([word, word])
    }
    /// Two copies of `a`.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_set1_epi64x(a: i64) -> __m128i {
        __m128i([a, a])
    }
    /// `e0` in the low 64 bits, `e1` in the high 64 bits.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_set_epi64x(e1: i64, e0: i64) -> __m128i {
        __m128i([e0, e1])
    }
    /// Carry-less 64x64 -> 128-bit product (`PCLMULQDQ`): bit 0 of `IMM8` picks the half of `a`, bit 4 picks the half of `b`.
    #[inline]
    #[target_feature(enable = "pclmulqdq")]
    #[rustc_legacy_const_generics(2)]
    pub fn _mm_clmulepi64_si128<const IMM8: i32>(a: __m128i, b: __m128i) -> __m128i {
        let x = a.0[(IMM8 & 1) as usize] as u64 as u128;
        let y = b.0[((IMM8 >> 4) & 1) as usize] as u64 as u128;
        let mut prod = 0u128;
        let mut bit = 0u32;
        while bit < 64 {
            if ((y >> bit) & 1) != 0 {
                prod ^= x << bit;
            }
            bit += 1;
        }
        __m128i([prod as u64 as i64, (prod >> 64) as u64 as i64])
    }
    /// Each byte is `a + b`, wrapping.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_add_epi8(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (bytes128(a), bytes128(b));
        from_bytes128(byte_lanes!(16, |i| add_u8(a[i], b[i])))
    }
    /// Each byte is `a + b` on unsigned bytes, stopping at 255.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_adds_epu8(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (bytes128(a), bytes128(b));
        from_bytes128(byte_lanes!(16, |i| adds_u8(a[i], b[i])))
    }
    /// Each byte is `a - b` on unsigned bytes, stopping at zero.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_subs_epu8(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (bytes128(a), bytes128(b));
        from_bytes128(byte_lanes!(16, |i| subs_u8(a[i], b[i])))
    }
    /// All ones in each byte where `a` is less than `b` as signed bytes, zero elsewhere.
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cmplt_epi8(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (bytes128(a), bytes128(b));
        from_bytes128(byte_lanes!(16, |i| if a[i] < b[i] { -1 } else { 0 }))
    }
    /// The 32 bytes `a:b` (`a` the high half) shifted right by `IMM8` bytes, the low 16 kept; a count above 31 gives zero.
    #[inline]
    #[target_feature(enable = "ssse3")]
    #[rustc_legacy_const_generics(2)]
    pub fn _mm_alignr_epi8<const IMM8: i32>(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (bytes128(a), bytes128(b));
        let shift = IMM8 as u32 as usize;
        from_bytes128(byte_lanes!(16, |i| {
            let k = i + shift;
            if k < 16 {
                b[k]
            } else if k < 32 {
                a[k - 16]
            } else {
                0
            }
        }))
    }
    /// Byte `i` is zero when byte `i` of `b` has its top bit set, else byte `b[i] & 15` of `a`.
    #[inline(always)]
    #[target_feature(enable = "ssse3")]
    pub fn _mm_shuffle_epi8(a: __m128i, b: __m128i) -> __m128i {
        let mut out = [0i8; 16];
        unsafe {
            crate::arch::asm!(
                "movdqu {x0}, [{a}]",
                "movdqu {x1}, [{b}]",
                "pshufb {x0}, {x1}",
                "movdqu [{out}], {x0}",
                a = in(reg) a.0.as_ptr(),
                b = in(reg) b.0.as_ptr(),
                out = in(reg) out.as_mut_ptr(),
                x0 = out(xmm_reg) _,
                x1 = out(xmm_reg) _,
                options(nostack, preserves_flags),
            );
        }
        from_bytes128(out)
    }
    /// 1 when `a & b` is all zeros, else 0.
    #[inline]
    #[target_feature(enable = "sse4.1")]
    pub fn _mm_testz_si128(a: __m128i, b: __m128i) -> i32 {
        let both = (a.0[0] & b.0[0]) | (a.0[1] & b.0[1]);
        if both == 0 {
            1
        } else {
            0
        }
    }

    // AVX and AVX2: 256 bits.

    /// The 32 bytes `e0` (lowest) to `e31` (highest).
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_setr_epi8(
        e0: i8,
        e1: i8,
        e2: i8,
        e3: i8,
        e4: i8,
        e5: i8,
        e6: i8,
        e7: i8,
        e8: i8,
        e9: i8,
        e10: i8,
        e11: i8,
        e12: i8,
        e13: i8,
        e14: i8,
        e15: i8,
        e16: i8,
        e17: i8,
        e18: i8,
        e19: i8,
        e20: i8,
        e21: i8,
        e22: i8,
        e23: i8,
        e24: i8,
        e25: i8,
        e26: i8,
        e27: i8,
        e28: i8,
        e29: i8,
        e30: i8,
        e31: i8,
    ) -> __m256i {
        from_bytes256([
            e0, e1, e2, e3, e4, e5, e6, e7, e8, e9, e10, e11, e12, e13, e14, e15, e16, e17, e18,
            e19, e20, e21, e22, e23, e24, e25, e26, e27, e28, e29, e30, e31,
        ])
    }
    /// The 32 bytes `e31` (highest) down to `e0` (lowest).
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_set_epi8(
        e31: i8,
        e30: i8,
        e29: i8,
        e28: i8,
        e27: i8,
        e26: i8,
        e25: i8,
        e24: i8,
        e23: i8,
        e22: i8,
        e21: i8,
        e20: i8,
        e19: i8,
        e18: i8,
        e17: i8,
        e16: i8,
        e15: i8,
        e14: i8,
        e13: i8,
        e12: i8,
        e11: i8,
        e10: i8,
        e9: i8,
        e8: i8,
        e7: i8,
        e6: i8,
        e5: i8,
        e4: i8,
        e3: i8,
        e2: i8,
        e1: i8,
        e0: i8,
    ) -> __m256i {
        from_bytes256([
            e0, e1, e2, e3, e4, e5, e6, e7, e8, e9, e10, e11, e12, e13, e14, e15, e16, e17, e18,
            e19, e20, e21, e22, e23, e24, e25, e26, e27, e28, e29, e30, e31,
        ])
    }
    /// Sixteen copies of `a`.
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_set1_epi16(a: i16) -> __m256i {
        let lane = a as u16 as u64;
        let word = (lane | lane << 16 | lane << 32 | lane << 48) as i64;
        __m256i([word; 4])
    }
    /// Eight copies of `a`.
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_set1_epi32(a: i32) -> __m256i {
        let lane = a as u32 as u64;
        let word = (lane | lane << 32) as i64;
        __m256i([word; 4])
    }
    /// Four copies of `a`.
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_set1_epi64x(a: i64) -> __m256i {
        __m256i([a; 4])
    }
    /// `lo` in the low 128 bits, `hi` in the high 128 bits.
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_set_m128i(hi: __m128i, lo: __m128i) -> __m256i {
        __m256i([lo.0[0], lo.0[1], hi.0[0], hi.0[1]])
    }
    /// `lo` in the low 128 bits, `hi` in the high 128 bits.
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_setr_m128i(lo: __m128i, hi: __m128i) -> __m256i {
        __m256i([lo.0[0], lo.0[1], hi.0[0], hi.0[1]])
    }
    /// Writes 32 bytes. Defined for any `mem_addr`, aligned or not, as the unaligned store is.
    #[inline]
    #[target_feature(enable = "avx")]
    pub unsafe fn _mm256_store_si256(mem_addr: *mut __m256i, a: __m256i) {
        unsafe { crate::ptr::write_unaligned(mem_addr, a) }
    }
    /// The low 128 bits.
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_castsi256_si128(a: __m256i) -> __m128i {
        __m128i([a.0[0], a.0[1]])
    }
    /// `a` in the low 128 bits; the high 128 bits are zero here (upstream leaves them undefined).
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_castsi128_si256(a: __m128i) -> __m256i {
        __m256i([a.0[0], a.0[1], 0, 0])
    }
    /// 1 when `a & b` is all zeros, else 0.
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_testz_si256(a: __m256i, b: __m256i) -> i32 {
        let both = (a.0[0] & b.0[0]) | (a.0[1] & b.0[1]) | (a.0[2] & b.0[2]) | (a.0[3] & b.0[3]);
        if both == 0 {
            1
        } else {
            0
        }
    }
    /// All ones in each byte where `a` is greater than `b` as signed bytes, zero elsewhere.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_cmpgt_epi8(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (bytes256(a), bytes256(b));
        from_bytes256(byte_lanes!(32, |i| if a[i] > b[i] { -1 } else { 0 }))
    }
    /// Each byte is `a + b`, wrapping.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_add_epi8(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (bytes256(a), bytes256(b));
        from_bytes256(byte_lanes!(32, |i| add_u8(a[i], b[i])))
    }
    /// Each byte is `a - b`, wrapping.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_sub_epi8(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (bytes256(a), bytes256(b));
        from_bytes256(byte_lanes!(32, |i| a[i].wrapping_sub(b[i])))
    }
    /// Each byte is `a + b` on unsigned bytes, stopping at 255.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_adds_epu8(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (bytes256(a), bytes256(b));
        from_bytes256(byte_lanes!(32, |i| adds_u8(a[i], b[i])))
    }
    /// Each byte is `a - b` on unsigned bytes, stopping at zero.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_subs_epu8(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (bytes256(a), bytes256(b));
        from_bytes256(byte_lanes!(32, |i| subs_u8(a[i], b[i])))
    }
    /// Each byte is the smaller of the two, compared as unsigned.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_min_epu8(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (bytes256(a), bytes256(b));
        from_bytes256(byte_lanes!(32, |i| if (a[i] as u8) < (b[i] as u8) { a[i] } else { b[i] }))
    }
    /// Each byte is the larger of the two, compared as unsigned.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_max_epu8(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (bytes256(a), bytes256(b));
        from_bytes256(byte_lanes!(32, |i| if (a[i] as u8) > (b[i] as u8) { a[i] } else { b[i] }))
    }
    /// Each 16-bit lane shifted right by `IMM8` bits, zeros shifted in; a count above 15 gives zero.
    #[inline]
    #[target_feature(enable = "avx2")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm256_srli_epi16<const IMM8: i32>(a: __m256i) -> __m256i {
        let n = IMM8 as u32;
        __m256i([
            srli16_word(a.0[0], n),
            srli16_word(a.0[1], n),
            srli16_word(a.0[2], n),
            srli16_word(a.0[3], n),
        ])
    }
    /// Within each 128-bit lane: byte `i` is zero when byte `i` of `b` has its top bit set, else byte `b[i] & 15` of the same lane of `a`.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_shuffle_epi8(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (bytes256(a), bytes256(b));
        from_bytes256(byte_lanes!(32, |i| if b[i] < 0 {
            0
        } else {
            a[(i / 16) * 16 + (b[i] & 15) as usize]
        }))
    }
    /// Within each 128-bit lane, the 32 bytes `a:b` (`a` the high half) shifted right by `IMM8` bytes, the low 16 kept; a count above 31 gives zero.
    #[inline]
    #[target_feature(enable = "avx2")]
    #[rustc_legacy_const_generics(2)]
    pub fn _mm256_alignr_epi8<const IMM8: i32>(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (bytes256(a), bytes256(b));
        let shift = IMM8 as u32 as usize;
        from_bytes256(byte_lanes!(32, |i| {
            let base = (i / 16) * 16;
            let k = (i - base) + shift;
            if k < 16 {
                b[base + k]
            } else if k < 32 {
                a[base + k - 16]
            } else {
                0
            }
        }))
    }
    /// The low 128 bits of the result are the half of `a` or `b` that bits 3:0 of `IMM8` name, the high 128 bits the one bits 7:4 name.
    #[inline]
    #[target_feature(enable = "avx2")]
    #[rustc_legacy_const_generics(2)]
    pub fn _mm256_permute2x128_si256<const IMM8: i32>(a: __m256i, b: __m256i) -> __m256i {
        let low = select128(a, b, IMM8 & 0xf);
        let high = select128(a, b, (IMM8 >> 4) & 0xf);
        __m256i([low[0], low[1], high[0], high[1]])
    }
    /// The low 128 bits when bit 0 of `IMM1` is clear, else the high 128 bits.
    #[inline]
    #[target_feature(enable = "avx2")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm256_extracti128_si256<const IMM1: i32>(a: __m256i) -> __m128i {
        let at = ((IMM1 & 1) as usize) * 2;
        __m128i([a.0[at], a.0[at + 1]])
    }
    /// `a` with the low 128 bits replaced by `b` when bit 0 of `IMM1` is clear, else the high 128 bits.
    #[inline]
    #[target_feature(enable = "avx2")]
    #[rustc_legacy_const_generics(2)]
    pub fn _mm256_inserti128_si256<const IMM1: i32>(a: __m256i, b: __m128i) -> __m256i {
        let mut out = a.0;
        let at = ((IMM1 & 1) as usize) * 2;
        out[at] = b.0[0];
        out[at + 1] = b.0[1];
        __m256i(out)
    }
    /// Both 128-bit lanes of the result hold `a` (`VBROADCASTI128`).
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_broadcastsi128_si256(a: __m128i) -> __m256i {
        __m256i([a.0[0], a.0[1], a.0[0], a.0[1]])
    }

    // AVX-512: 512 bits and the masks. `avx512f` is the base, `avx512bw` adds the byte and word forms and
    // the 32 and 64 bit masks, `avx512vbmi` adds the byte permutes.

    /// Sixty-four copies of `a`.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_set1_epi8(a: i8) -> __m512i {
        from_bytes512([a; 64])
    }
    /// Thirty-two copies of `a`.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_set1_epi16(a: i16) -> __m512i {
        let lane = a as u16 as u64;
        let word = (lane | lane << 16 | lane << 32 | lane << 48) as i64;
        __m512i([word; 8])
    }
    /// Sixteen copies of `a`.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_set1_epi32(a: i32) -> __m512i {
        let lane = a as u32 as u64;
        let word = (lane | lane << 32) as i64;
        __m512i([word; 8])
    }
    /// Eight copies of `a`.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_set1_epi64(a: i64) -> __m512i {
        __m512i([a; 8])
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_setzero_si512() -> __m512i {
        __m512i([0; 8])
    }
    /// The eight 64-bit lanes `e7` (highest) down to `e0` (lowest).
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_set_epi64(
        e7: i64,
        e6: i64,
        e5: i64,
        e4: i64,
        e3: i64,
        e2: i64,
        e1: i64,
        e0: i64,
    ) -> __m512i {
        __m512i([e0, e1, e2, e3, e4, e5, e6, e7])
    }
    /// The eight 64-bit lanes `e0` (lowest) to `e7` (highest).
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_setr_epi64(
        e0: i64,
        e1: i64,
        e2: i64,
        e3: i64,
        e4: i64,
        e5: i64,
        e6: i64,
        e7: i64,
    ) -> __m512i {
        __m512i([e0, e1, e2, e3, e4, e5, e6, e7])
    }
    /// The 64 bytes `e63` (highest) down to `e0` (lowest).
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_set_epi8(
        e63: i8,
        e62: i8,
        e61: i8,
        e60: i8,
        e59: i8,
        e58: i8,
        e57: i8,
        e56: i8,
        e55: i8,
        e54: i8,
        e53: i8,
        e52: i8,
        e51: i8,
        e50: i8,
        e49: i8,
        e48: i8,
        e47: i8,
        e46: i8,
        e45: i8,
        e44: i8,
        e43: i8,
        e42: i8,
        e41: i8,
        e40: i8,
        e39: i8,
        e38: i8,
        e37: i8,
        e36: i8,
        e35: i8,
        e34: i8,
        e33: i8,
        e32: i8,
        e31: i8,
        e30: i8,
        e29: i8,
        e28: i8,
        e27: i8,
        e26: i8,
        e25: i8,
        e24: i8,
        e23: i8,
        e22: i8,
        e21: i8,
        e20: i8,
        e19: i8,
        e18: i8,
        e17: i8,
        e16: i8,
        e15: i8,
        e14: i8,
        e13: i8,
        e12: i8,
        e11: i8,
        e10: i8,
        e9: i8,
        e8: i8,
        e7: i8,
        e6: i8,
        e5: i8,
        e4: i8,
        e3: i8,
        e2: i8,
        e1: i8,
        e0: i8,
    ) -> __m512i {
        from_bytes512([
            e0, e1, e2, e3, e4, e5, e6, e7, e8, e9, e10, e11, e12, e13, e14, e15, e16, e17, e18,
            e19, e20, e21, e22, e23, e24, e25, e26, e27, e28, e29, e30, e31, e32, e33, e34, e35,
            e36, e37, e38, e39, e40, e41, e42, e43, e44, e45, e46, e47, e48, e49, e50, e51, e52,
            e53, e54, e55, e56, e57, e58, e59, e60, e61, e62, e63,
        ])
    }
    /// Reads 64 bytes. Defined for any `mem_addr`, aligned or not, as the unaligned load is.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub unsafe fn _mm512_load_si512(mem_addr: *const __m512i) -> __m512i {
        unsafe { crate::ptr::read_unaligned(mem_addr) }
    }
    /// Reads 64 bytes. `mem_addr` need not be aligned.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub unsafe fn _mm512_loadu_si512(mem_addr: *const __m512i) -> __m512i {
        unsafe { crate::ptr::read_unaligned(mem_addr) }
    }
    /// Writes 64 bytes. Defined for any `mem_addr`, aligned or not, as the unaligned store is.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub unsafe fn _mm512_store_si512(mem_addr: *mut __m512i, a: __m512i) {
        unsafe { crate::ptr::write_unaligned(mem_addr, a) }
    }
    /// Writes 64 bytes. `mem_addr` need not be aligned.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub unsafe fn _mm512_storeu_si512(mem_addr: *mut __m512i, a: __m512i) {
        unsafe { crate::ptr::write_unaligned(mem_addr, a) }
    }
    /// Reads the bytes whose bit in `k` is set and gives zero for the others; the others are not read, so they may be unmapped.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub unsafe fn _mm512_maskz_loadu_epi8(k: __mmask64, mem_addr: *const i8) -> __m512i {
        let mut out = [0i8; 64];
        let mut i = 0;
        while i < 64 {
            if bit_set!(k, i) {
                out[i] = unsafe { *mem_addr.add(i) };
            }
            i += 1;
        }
        from_bytes512(out)
    }
    /// Reads the bytes whose bit in `k` is set and keeps the byte of `src` for the others; the others are not read.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub unsafe fn _mm512_mask_loadu_epi8(
        src: __m512i,
        k: __mmask64,
        mem_addr: *const i8,
    ) -> __m512i {
        let mut out = bytes512(src);
        let mut i = 0;
        while i < 64 {
            if bit_set!(k, i) {
                out[i] = unsafe { *mem_addr.add(i) };
            }
            i += 1;
        }
        from_bytes512(out)
    }
    /// Writes the bytes of `a` whose bit in `k` is set; the others are not written.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub unsafe fn _mm512_mask_storeu_epi8(mem_addr: *mut i8, k: __mmask64, a: __m512i) {
        let a = bytes512(a);
        let mut i = 0;
        while i < 64 {
            if bit_set!(k, i) {
                unsafe {
                    *mem_addr.add(i) = a[i];
                }
            }
            i += 1;
        }
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_and_si512(a: __m512i, b: __m512i) -> __m512i {
        let mut out = [0i64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i] & b.0[i];
            i += 1;
        }
        __m512i(out)
    }
    /// `!a & b`.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_andnot_si512(a: __m512i, b: __m512i) -> __m512i {
        let mut out = [0i64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = !a.0[i] & b.0[i];
            i += 1;
        }
        __m512i(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_or_si512(a: __m512i, b: __m512i) -> __m512i {
        let mut out = [0i64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i] | b.0[i];
            i += 1;
        }
        __m512i(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_xor_si512(a: __m512i, b: __m512i) -> __m512i {
        let mut out = [0i64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i] ^ b.0[i];
            i += 1;
        }
        __m512i(out)
    }
    /// Each bit of the result is bit `(a << 2) | (b << 1) | c` of `IMM8`, where `a`, `b` and `c` are the bits of the three operands there.
    #[inline]
    #[target_feature(enable = "avx512f")]
    #[rustc_legacy_const_generics(3)]
    pub fn _mm512_ternarylogic_epi32<const IMM8: i32>(
        a: __m512i,
        b: __m512i,
        c: __m512i,
    ) -> __m512i {
        let imm = IMM8 as u32;
        let mut out = [0i64; 8];
        let mut lane = 0;
        while lane < 8 {
            let (x, y, z) = (a.0[lane], b.0[lane], c.0[lane]);
            let mut result = 0i64;
            let mut row = 0u32;
            while row < 8 {
                if ((imm >> row) & 1) != 0 {
                    let ta = if (row & 4) != 0 { x } else { !x };
                    let tb = if (row & 2) != 0 { y } else { !y };
                    let tc = if (row & 1) != 0 { z } else { !z };
                    result = result | (ta & tb & tc);
                }
                row += 1;
            }
            out[lane] = result;
            lane += 1;
        }
        __m512i(out)
    }
    /// Each 16-bit lane shifted right by `IMM8` bits, zeros shifted in; a count above 15 gives zero.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm512_srli_epi16<const IMM8: u32>(a: __m512i) -> __m512i {
        let mut out = [0i64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = srli16_word(a.0[i], IMM8);
            i += 1;
        }
        __m512i(out)
    }
    /// Each byte is `a + b`, wrapping.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_add_epi8(a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (bytes512(a), bytes512(b));
        from_bytes512(byte_lanes!(64, |i| add_u8(a[i], b[i])))
    }
    /// Each byte is `a - b`, wrapping.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_sub_epi8(a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (bytes512(a), bytes512(b));
        from_bytes512(byte_lanes!(64, |i| a[i].wrapping_sub(b[i])))
    }
    /// Each byte is `a + b` on unsigned bytes, stopping at 255.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_adds_epu8(a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (bytes512(a), bytes512(b));
        from_bytes512(byte_lanes!(64, |i| adds_u8(a[i], b[i])))
    }
    /// Each byte is `a - b` on unsigned bytes, stopping at zero.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_subs_epu8(a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (bytes512(a), bytes512(b));
        from_bytes512(byte_lanes!(64, |i| subs_u8(a[i], b[i])))
    }
    /// The bytes of `subs_epu8` where the bit in `k` is set, the bytes of `src` elsewhere.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_mask_subs_epu8(src: __m512i, k: __mmask64, a: __m512i, b: __m512i) -> __m512i {
        let (src, a, b) = (bytes512(src), bytes512(a), bytes512(b));
        from_bytes512(byte_lanes!(64, |i| if bit_set!(k, i) {
            subs_u8(a[i], b[i])
        } else {
            src[i]
        }))
    }
    /// The bytes of `subs_epu8` where the bit in `k` is set, zero elsewhere.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_maskz_subs_epu8(k: __mmask64, a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (bytes512(a), bytes512(b));
        from_bytes512(byte_lanes!(64, |i| if bit_set!(k, i) { subs_u8(a[i], b[i]) } else { 0 }))
    }
    /// Each byte is the smaller of the two, compared as unsigned.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_min_epu8(a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (bytes512(a), bytes512(b));
        from_bytes512(byte_lanes!(64, |i| if (a[i] as u8) < (b[i] as u8) { a[i] } else { b[i] }))
    }
    /// Each byte is the larger of the two, compared as unsigned.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_max_epu8(a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (bytes512(a), bytes512(b));
        from_bytes512(byte_lanes!(64, |i| if (a[i] as u8) > (b[i] as u8) { a[i] } else { b[i] }))
    }
    /// The byte of `b` where the bit in `k` is set, the byte of `a` elsewhere.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_mask_blend_epi8(k: __mmask64, a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (bytes512(a), bytes512(b));
        from_bytes512(byte_lanes!(64, |i| if bit_set!(k, i) { b[i] } else { a[i] }))
    }
    /// Within each 128-bit lane: byte `i` is zero when byte `i` of `b` has its top bit set, else byte `b[i] & 15` of the same lane of `a`.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_shuffle_epi8(a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (bytes512(a), bytes512(b));
        from_bytes512(byte_lanes!(64, |i| if b[i] < 0 {
            0
        } else {
            a[(i / 16) * 16 + (b[i] & 15) as usize]
        }))
    }
    /// Within each 128-bit lane, the 32 bytes `a:b` (`a` the high half) shifted right by `IMM8` bytes, the low 16 kept; a count above 31 gives zero.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    #[rustc_legacy_const_generics(2)]
    pub fn _mm512_alignr_epi8<const IMM8: i32>(a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (bytes512(a), bytes512(b));
        let shift = IMM8 as u32 as usize;
        from_bytes512(byte_lanes!(64, |i| {
            let base = (i / 16) * 16;
            let k = (i - base) + shift;
            if k < 16 {
                b[base + k]
            } else if k < 32 {
                a[base + k - 16]
            } else {
                0
            }
        }))
    }
    /// Each 64-bit lane of the result is a lane of `a` or `b`: bits 2:0 of the same lane of `idx` pick which, and bit 3 picks `b` over `a`.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_permutex2var_epi64(a: __m512i, idx: __m512i, b: __m512i) -> __m512i {
        let mut out = [0i64; 8];
        let mut i = 0;
        while i < 8 {
            let sel = idx.0[i];
            let at = (sel & 7) as usize;
            out[i] = if (sel & 8) != 0 { b.0[at] } else { a.0[at] };
            i += 1;
        }
        __m512i(out)
    }
    /// Byte `i` of the result is byte `idx[i] & 63` of `a`.
    #[inline]
    #[target_feature(enable = "avx512vbmi")]
    pub fn _mm512_permutexvar_epi8(idx: __m512i, a: __m512i) -> __m512i {
        let (idx, a) = (bytes512(idx), bytes512(a));
        from_bytes512(byte_lanes!(64, |i| a[(idx[i] & 63) as usize]))
    }
    /// The byte `idx[i] & 63` of `a` where the bit in `k` is set, zero elsewhere.
    #[inline]
    #[target_feature(enable = "avx512vbmi")]
    pub fn _mm512_maskz_permutexvar_epi8(k: __mmask64, idx: __m512i, a: __m512i) -> __m512i {
        let (idx, a) = (bytes512(idx), bytes512(a));
        from_bytes512(byte_lanes!(64, |i| if bit_set!(k, i) {
            a[(idx[i] & 63) as usize]
        } else {
            0
        }))
    }
    /// Byte `i` of the result is a byte of `a` or `b`: bits 5:0 of `idx[i]` pick which, and bit 6 picks `b` over `a`.
    #[inline]
    #[target_feature(enable = "avx512vbmi")]
    pub fn _mm512_permutex2var_epi8(a: __m512i, idx: __m512i, b: __m512i) -> __m512i {
        let (a, idx, b) = (bytes512(a), bytes512(idx), bytes512(b));
        from_bytes512(byte_lanes!(64, |i| {
            let at = (idx[i] & 63) as usize;
            if (idx[i] & 64) != 0 {
                b[at]
            } else {
                a[at]
            }
        }))
    }
    /// The low 256 bits when bit 0 of `IMM1` is clear, else the high 256 bits.
    #[inline]
    #[target_feature(enable = "avx512f")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm512_extracti64x4_epi64<const IMM1: i32>(a: __m512i) -> __m256i {
        let at = ((IMM1 & 1) as usize) * 4;
        __m256i([a.0[at], a.0[at + 1], a.0[at + 2], a.0[at + 3]])
    }
    /// The 128 bits that bits 1:0 of `IMM2` name, counting from the low end.
    #[inline]
    #[target_feature(enable = "avx512f")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm512_extracti32x4_epi32<const IMM2: i32>(a: __m512i) -> __m128i {
        let at = ((IMM2 & 3) as usize) * 2;
        __m128i([a.0[at], a.0[at + 1]])
    }
    /// `a` with the low 256 bits replaced by `b` when bit 0 of `IMM8` is clear, else the high 256 bits.
    #[inline]
    #[target_feature(enable = "avx512f")]
    #[rustc_legacy_const_generics(2)]
    pub fn _mm512_inserti64x4<const IMM8: i32>(a: __m512i, b: __m256i) -> __m512i {
        let mut out = a.0;
        let at = ((IMM8 & 1) as usize) * 4;
        out[at] = b.0[0];
        out[at + 1] = b.0[1];
        out[at + 2] = b.0[2];
        out[at + 3] = b.0[3];
        __m512i(out)
    }
    /// The low 256 bits.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_castsi512_si256(a: __m512i) -> __m256i {
        __m256i([a.0[0], a.0[1], a.0[2], a.0[3]])
    }
    /// The low 128 bits.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_castsi512_si128(a: __m512i) -> __m128i {
        __m128i([a.0[0], a.0[1]])
    }
    /// `a` in the low 256 bits; the high 256 bits are zero here (upstream leaves them undefined).
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_castsi256_si512(a: __m256i) -> __m512i {
        __m512i([a.0[0], a.0[1], a.0[2], a.0[3], 0, 0, 0, 0])
    }
    /// `a` in the low 256 bits, zero in the high 256 bits.
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_zextsi256_si512(a: __m256i) -> __m512i {
        __m512i([a.0[0], a.0[1], a.0[2], a.0[3], 0, 0, 0, 0])
    }
    /// Bit `i` is the top bit of byte `i`.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_movepi8_mask(a: __m512i) -> __mmask64 {
        let a = bytes512(a);
        bit_lanes!(64, u64, |i| a[i] < 0)
    }
    /// All ones in each byte whose bit in `k` is set, zero elsewhere.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_movm_epi8(k: __mmask64) -> __m512i {
        from_bytes512(byte_lanes!(64, |i| if bit_set!(k, i) { -1 } else { 0 }))
    }
    /// Bit `i` is set where `a[i] & b[i]` is not zero.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_test_epi8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| (a[i] & b[i]) != 0)
    }
    /// `_mm512_test_epi8_mask` anded with `k1`.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_mask_test_epi8_mask(k1: __mmask64, a: __m512i, b: __m512i) -> __mmask64 {
        k1 & _mm512_test_epi8_mask(a, b)
    }
    /// Bit `i` is set where `a[i] & b[i]` is zero.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_testn_epi8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| (a[i] & b[i]) == 0)
    }
    /// Bit `i` is set where the bytes are equal.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_cmpeq_epi8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| a[i] == b[i])
    }
    /// `_mm512_cmpeq_epi8_mask` anded with `k1`.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_mask_cmpeq_epi8_mask(k1: __mmask64, a: __m512i, b: __m512i) -> __mmask64 {
        k1 & _mm512_cmpeq_epi8_mask(a, b)
    }
    /// Bit `i` is set where the bytes are not equal.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_cmpneq_epi8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| a[i] != b[i])
    }
    /// Bit `i` is set where `a[i]` is greater than `b[i]` as signed bytes.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_cmpgt_epi8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| a[i] > b[i])
    }
    /// Bit `i` is set where `a[i]` is less than `b[i]` as signed bytes.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_cmplt_epi8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| a[i] < b[i])
    }
    /// Bit `i` is set where the bytes are equal.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_cmpeq_epu8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| a[i] == b[i])
    }
    /// Bit `i` is set where `a[i]` is less than `b[i]` as unsigned bytes.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_cmplt_epu8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| (a[i] as u8) < (b[i] as u8))
    }
    /// `_mm512_cmplt_epu8_mask` anded with `k1`.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_mask_cmplt_epu8_mask(k1: __mmask64, a: __m512i, b: __m512i) -> __mmask64 {
        k1 & _mm512_cmplt_epu8_mask(a, b)
    }
    /// Bit `i` is set where `a[i]` is greater than `b[i]` as unsigned bytes.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_cmpgt_epu8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| (a[i] as u8) > (b[i] as u8))
    }
    /// Bit `i` is set where `a[i]` is at most `b[i]` as unsigned bytes.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_cmple_epu8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| (a[i] as u8) <= (b[i] as u8))
    }
    /// Bit `i` is set where `a[i]` is at least `b[i]` as unsigned bytes.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_cmpge_epu8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| (a[i] as u8) >= (b[i] as u8))
    }
    /// Bit `i` is set where the bytes are not equal.
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _mm512_cmpneq_epu8_mask(a: __m512i, b: __m512i) -> __mmask64 {
        let (a, b) = (bytes512(a), bytes512(b));
        bit_lanes!(64, u64, |i| a[i] != b[i])
    }

    // The mask registers as plain integers: and, or, xor, and-not (`!a & b`), not, and the moves to and from a
    // general register. Eight bits need `avx512dq`, sixteen `avx512f`, thirty-two and sixty-four `avx512bw`.

    #[inline]
    #[target_feature(enable = "avx512dq")]
    pub fn _kand_mask8(a: __mmask8, b: __mmask8) -> __mmask8 {
        a & b
    }
    #[inline]
    #[target_feature(enable = "avx512dq")]
    pub fn _kor_mask8(a: __mmask8, b: __mmask8) -> __mmask8 {
        a | b
    }
    #[inline]
    #[target_feature(enable = "avx512dq")]
    pub fn _kxor_mask8(a: __mmask8, b: __mmask8) -> __mmask8 {
        a ^ b
    }
    #[inline]
    #[target_feature(enable = "avx512dq")]
    pub fn _kandn_mask8(a: __mmask8, b: __mmask8) -> __mmask8 {
        !a & b
    }
    #[inline]
    #[target_feature(enable = "avx512dq")]
    pub fn _knot_mask8(a: __mmask8) -> __mmask8 {
        !a
    }
    #[inline]
    #[target_feature(enable = "avx512dq")]
    pub fn _cvtmask8_u32(a: __mmask8) -> u32 {
        a as u32
    }
    #[inline]
    #[target_feature(enable = "avx512dq")]
    pub fn _cvtu32_mask8(a: u32) -> __mmask8 {
        a as u8
    }

    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _kand_mask16(a: __mmask16, b: __mmask16) -> __mmask16 {
        a & b
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _kor_mask16(a: __mmask16, b: __mmask16) -> __mmask16 {
        a | b
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _kxor_mask16(a: __mmask16, b: __mmask16) -> __mmask16 {
        a ^ b
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _kandn_mask16(a: __mmask16, b: __mmask16) -> __mmask16 {
        !a & b
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _knot_mask16(a: __mmask16) -> __mmask16 {
        !a
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _cvtmask16_u32(a: __mmask16) -> u32 {
        a as u32
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _cvtu32_mask16(a: u32) -> __mmask16 {
        a as u16
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_kand(a: __mmask16, b: __mmask16) -> __mmask16 {
        a & b
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_kor(a: __mmask16, b: __mmask16) -> __mmask16 {
        a | b
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_kxor(a: __mmask16, b: __mmask16) -> __mmask16 {
        a ^ b
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_kandn(a: __mmask16, b: __mmask16) -> __mmask16 {
        !a & b
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_knot(a: __mmask16) -> __mmask16 {
        !a
    }

    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _kand_mask32(a: __mmask32, b: __mmask32) -> __mmask32 {
        a & b
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _kor_mask32(a: __mmask32, b: __mmask32) -> __mmask32 {
        a | b
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _kxor_mask32(a: __mmask32, b: __mmask32) -> __mmask32 {
        a ^ b
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _kandn_mask32(a: __mmask32, b: __mmask32) -> __mmask32 {
        !a & b
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _knot_mask32(a: __mmask32) -> __mmask32 {
        !a
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _cvtmask32_u32(a: __mmask32) -> u32 {
        a
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _cvtu32_mask32(a: u32) -> __mmask32 {
        a
    }

    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _kand_mask64(a: __mmask64, b: __mmask64) -> __mmask64 {
        a & b
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _kor_mask64(a: __mmask64, b: __mmask64) -> __mmask64 {
        a | b
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _kxor_mask64(a: __mmask64, b: __mmask64) -> __mmask64 {
        a ^ b
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _kandn_mask64(a: __mmask64, b: __mmask64) -> __mmask64 {
        !a & b
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _knot_mask64(a: __mmask64) -> __mmask64 {
        !a
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _cvtmask64_u64(a: __mmask64) -> u64 {
        a
    }
    #[inline]
    #[target_feature(enable = "avx512bw")]
    pub fn _cvtu64_mask64(a: u64) -> __mmask64 {
        a
    }

    // Floating-point and 32/64-bit integer SIMD operations used by `libm-rs`.

    #[repr(C, align(16))]
    pub struct __m128(pub(crate) [f32; 4]);
    #[repr(C, align(16))]
    pub struct __m128d(pub(crate) [f64; 2]);
    #[repr(C, align(32))]
    pub struct __m256(pub(crate) [f32; 8]);
    #[repr(C, align(32))]
    pub struct __m256d(pub(crate) [f64; 4]);
    #[repr(C, align(64))]
    pub struct __m512(pub(crate) [f32; 16]);
    #[repr(C, align(64))]
    pub struct __m512d(pub(crate) [f64; 8]);

    macro_rules! impl_x86_vec {
        ($($t:ident),*) => {$(
            impl Copy for $t {}
            impl Clone for $t {
                fn clone(&self) -> Self {
                    *self
                }
            }
            impl crate::fmt::Debug for $t {
                fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
                    crate::fmt::Debug::fmt(&self.0, f)
                }
            }
        )*};
    }
    impl_x86_vec!(__m128, __m128d, __m256, __m256d, __m512, __m512d);

    pub const _CMP_LT_OQ: i32 = 17;
    pub const _CMP_GE_OQ: i32 = 29;
    pub const _CMP_GT_OQ: i32 = 30;

    fn i32x4(a: __m128i) -> [i32; 4] {
        unsafe { crate::mem::transmute(a) }
    }
    fn from_i32x4(a: [i32; 4]) -> __m128i {
        unsafe { crate::mem::transmute(a) }
    }
    fn i32x8(a: __m256i) -> [i32; 8] {
        unsafe { crate::mem::transmute(a) }
    }
    fn from_i32x8(a: [i32; 8]) -> __m256i {
        unsafe { crate::mem::transmute(a) }
    }
    fn i32x16(a: __m512i) -> [i32; 16] {
        unsafe { crate::mem::transmute(a) }
    }
    fn from_i32x16(a: [i32; 16]) -> __m512i {
        unsafe { crate::mem::transmute(a) }
    }

    fn round_ties_even_i32(x: f32) -> i32 {
        let d = x as f64;
        let abs = d.abs();
        if !d.is_finite() || abs >= 2147483648.0 {
            return i32::MIN;
        }
        let integer = abs as u64;
        let fraction = abs - integer as f64;
        let inc = fraction > 0.5 || (fraction == 0.5 && (integer & 1) != 0);
        let mag = (integer + inc as u64) as i64;
        (if d < 0.0 { -mag } else { mag }) as i32
    }

    fn cmp_pred_f64(a: f64, b: f64, imm: i32) -> bool {
        match imm {
            _CMP_LT_OQ => a < b,
            _CMP_GE_OQ => a >= b,
            _CMP_GT_OQ => a > b,
            _ => false,
        }
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_castsi128_ps(a: __m128i) -> __m128 {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_castps_si128(a: __m128) -> __m128i {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_castsi128_pd(a: __m128i) -> __m128d {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_castpd_si128(a: __m128d) -> __m128i {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "sse")]
    pub fn _mm_set1_ps(a: f32) -> __m128 {
        __m128([a; 4])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_set1_pd(a: f64) -> __m128d {
        __m128d([a; 2])
    }
    #[inline]
    #[target_feature(enable = "sse")]
    pub fn _mm_and_ps(a: __m128, b: __m128) -> __m128 {
        _mm_castsi128_ps(_mm_and_si128(_mm_castps_si128(a), _mm_castps_si128(b)))
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_and_pd(a: __m128d, b: __m128d) -> __m128d {
        _mm_castsi128_pd(_mm_and_si128(_mm_castpd_si128(a), _mm_castpd_si128(b)))
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_andnot_pd(a: __m128d, b: __m128d) -> __m128d {
        _mm_castsi128_pd(_mm_andnot_si128(_mm_castpd_si128(a), _mm_castpd_si128(b)))
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_or_pd(a: __m128d, b: __m128d) -> __m128d {
        _mm_castsi128_pd(_mm_or_si128(_mm_castpd_si128(a), _mm_castpd_si128(b)))
    }
    #[inline]
    #[target_feature(enable = "sse")]
    pub fn _mm_cmplt_ps(a: __m128, b: __m128) -> __m128 {
        let mut out = [0u32; 4];
        let mut i = 0;
        while i < 4 {
            out[i] = if a.0[i] < b.0[i] { u32::MAX } else { 0 };
            i += 1;
        }
        unsafe { crate::mem::transmute(out) }
    }
    #[inline]
    #[target_feature(enable = "sse")]
    pub fn _mm_cmpge_ps(a: __m128, b: __m128) -> __m128 {
        let mut out = [0u32; 4];
        let mut i = 0;
        while i < 4 {
            out[i] = if a.0[i] >= b.0[i] { u32::MAX } else { 0 };
            i += 1;
        }
        unsafe { crate::mem::transmute(out) }
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cmplt_pd(a: __m128d, b: __m128d) -> __m128d {
        let out = [
            if a.0[0] < b.0[0] { u64::MAX } else { 0 },
            if a.0[1] < b.0[1] { u64::MAX } else { 0 },
        ];
        unsafe { crate::mem::transmute(out) }
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cmpge_pd(a: __m128d, b: __m128d) -> __m128d {
        let out = [
            if a.0[0] >= b.0[0] { u64::MAX } else { 0 },
            if a.0[1] >= b.0[1] { u64::MAX } else { 0 },
        ];
        unsafe { crate::mem::transmute(out) }
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cmpgt_pd(a: __m128d, b: __m128d) -> __m128d {
        let out = [
            if a.0[0] > b.0[0] { u64::MAX } else { 0 },
            if a.0[1] > b.0[1] { u64::MAX } else { 0 },
        ];
        unsafe { crate::mem::transmute(out) }
    }
    #[inline]
    #[target_feature(enable = "sse")]
    pub fn _mm_movemask_ps(a: __m128) -> i32 {
        let bits: [u32; 4] = unsafe { crate::mem::transmute(a) };
        let mut mask = 0i32;
        let mut i = 0;
        while i < 4 {
            if (bits[i] >> 31) != 0 {
                mask |= 1 << i;
            }
            i += 1;
        }
        mask
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_movemask_pd(a: __m128d) -> i32 {
        let bits: [u64; 2] = unsafe { crate::mem::transmute(a) };
        (((bits[0] >> 63) as i32) & 1) | ((((bits[1] >> 63) as i32) & 1) << 1)
    }
    #[inline]
    #[target_feature(enable = "sse")]
    pub fn _mm_add_ps(a: __m128, b: __m128) -> __m128 {
        __m128([a.0[0] + b.0[0], a.0[1] + b.0[1], a.0[2] + b.0[2], a.0[3] + b.0[3]])
    }
    #[inline]
    #[target_feature(enable = "sse")]
    pub fn _mm_sub_ps(a: __m128, b: __m128) -> __m128 {
        __m128([a.0[0] - b.0[0], a.0[1] - b.0[1], a.0[2] - b.0[2], a.0[3] - b.0[3]])
    }
    #[inline]
    #[target_feature(enable = "sse")]
    pub fn _mm_mul_ps(a: __m128, b: __m128) -> __m128 {
        __m128([a.0[0] * b.0[0], a.0[1] * b.0[1], a.0[2] * b.0[2], a.0[3] * b.0[3]])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_add_pd(a: __m128d, b: __m128d) -> __m128d {
        __m128d([a.0[0] + b.0[0], a.0[1] + b.0[1]])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_sub_pd(a: __m128d, b: __m128d) -> __m128d {
        __m128d([a.0[0] - b.0[0], a.0[1] - b.0[1]])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_mul_pd(a: __m128d, b: __m128d) -> __m128d {
        __m128d([a.0[0] * b.0[0], a.0[1] * b.0[1]])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_div_pd(a: __m128d, b: __m128d) -> __m128d {
        __m128d([a.0[0] / b.0[0], a.0[1] / b.0[1]])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cvtps_epi32(a: __m128) -> __m128i {
        from_i32x4([
            round_ties_even_i32(a.0[0]),
            round_ties_even_i32(a.0[1]),
            round_ties_even_i32(a.0[2]),
            round_ties_even_i32(a.0[3]),
        ])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_cvtepi32_ps(a: __m128i) -> __m128 {
        let v = i32x4(a);
        __m128([v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_add_epi32(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (i32x4(a), i32x4(b));
        from_i32x4([
            a[0].wrapping_add(b[0]),
            a[1].wrapping_add(b[1]),
            a[2].wrapping_add(b[2]),
            a[3].wrapping_add(b[3]),
        ])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_sub_epi32(a: __m128i, b: __m128i) -> __m128i {
        let (a, b) = (i32x4(a), i32x4(b));
        from_i32x4([
            a[0].wrapping_sub(b[0]),
            a[1].wrapping_sub(b[1]),
            a[2].wrapping_sub(b[2]),
            a[3].wrapping_sub(b[3]),
        ])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    pub fn _mm_add_epi64(a: __m128i, b: __m128i) -> __m128i {
        __m128i([a.0[0].wrapping_add(b.0[0]), a.0[1].wrapping_add(b.0[1])])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm_slli_epi32<const IMM8: i32>(a: __m128i) -> __m128i {
        let v = i32x4(a);
        let n = IMM8 as u32;
        if n > 31 {
            return _mm_setzero_si128();
        }
        from_i32x4([
            ((v[0] as u32) << n) as i32,
            ((v[1] as u32) << n) as i32,
            ((v[2] as u32) << n) as i32,
            ((v[3] as u32) << n) as i32,
        ])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm_srai_epi32<const IMM8: i32>(a: __m128i) -> __m128i {
        let v = i32x4(a);
        let n = if (IMM8 as u32) > 31 { 31 } else { IMM8 as u32 };
        from_i32x4([v[0] >> n, v[1] >> n, v[2] >> n, v[3] >> n])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm_slli_epi64<const IMM8: i32>(a: __m128i) -> __m128i {
        let n = IMM8 as u32;
        if n > 63 {
            return _mm_setzero_si128();
        }
        __m128i([((a.0[0] as u64) << n) as i64, ((a.0[1] as u64) << n) as i64])
    }
    #[inline]
    #[target_feature(enable = "sse2")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm_srli_epi64<const IMM8: i32>(a: __m128i) -> __m128i {
        let n = IMM8 as u32;
        if n > 63 {
            return _mm_setzero_si128();
        }
        __m128i([((a.0[0] as u64) >> n) as i64, ((a.0[1] as u64) >> n) as i64])
    }

    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_castsi256_ps(a: __m256i) -> __m256 {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_castps_si256(a: __m256) -> __m256i {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_castsi256_pd(a: __m256i) -> __m256d {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_castpd_si256(a: __m256d) -> __m256i {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_set1_ps(a: f32) -> __m256 {
        __m256([a; 8])
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_set1_pd(a: f64) -> __m256d {
        __m256d([a; 4])
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_and_ps(a: __m256, b: __m256) -> __m256 {
        _mm256_castsi256_ps(_mm256_and_si256(_mm256_castps_si256(a), _mm256_castps_si256(b)))
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_and_pd(a: __m256d, b: __m256d) -> __m256d {
        _mm256_castsi256_pd(_mm256_and_si256(_mm256_castpd_si256(a), _mm256_castpd_si256(b)))
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_blendv_pd(a: __m256d, b: __m256d, mask: __m256d) -> __m256d {
        let mbits = _mm256_castpd_si256(mask);
        let mut out = [0.0f64; 4];
        let mut i = 0;
        while i < 4 {
            out[i] = if mbits.0[i] < 0 { b.0[i] } else { a.0[i] };
            i += 1;
        }
        __m256d(out)
    }
    #[inline]
    #[target_feature(enable = "avx")]
    #[rustc_legacy_const_generics(2)]
    pub fn _mm256_cmp_ps<const IMM8: i32>(a: __m256, b: __m256) -> __m256 {
        let mut out = [0u32; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = if cmp_pred_f64(a.0[i] as f64, b.0[i] as f64, IMM8) { u32::MAX } else { 0 };
            i += 1;
        }
        unsafe { crate::mem::transmute(out) }
    }
    #[inline]
    #[target_feature(enable = "avx")]
    #[rustc_legacy_const_generics(2)]
    pub fn _mm256_cmp_pd<const IMM8: i32>(a: __m256d, b: __m256d) -> __m256d {
        let mut out = [0u64; 4];
        let mut i = 0;
        while i < 4 {
            out[i] = if cmp_pred_f64(a.0[i], b.0[i], IMM8) { u64::MAX } else { 0 };
            i += 1;
        }
        unsafe { crate::mem::transmute(out) }
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_movemask_ps(a: __m256) -> i32 {
        let bits: [u32; 8] = unsafe { crate::mem::transmute(a) };
        let mut mask = 0i32;
        let mut i = 0;
        while i < 8 {
            if (bits[i] >> 31) != 0 {
                mask |= 1 << i;
            }
            i += 1;
        }
        mask
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_movemask_pd(a: __m256d) -> i32 {
        let bits: [u64; 4] = unsafe { crate::mem::transmute(a) };
        let mut mask = 0i32;
        let mut i = 0;
        while i < 4 {
            if (bits[i] >> 63) != 0 {
                mask |= 1 << i;
            }
            i += 1;
        }
        mask
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_add_ps(a: __m256, b: __m256) -> __m256 {
        let mut out = [0.0f32; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i] + b.0[i];
            i += 1;
        }
        __m256(out)
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_sub_ps(a: __m256, b: __m256) -> __m256 {
        let mut out = [0.0f32; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i] - b.0[i];
            i += 1;
        }
        __m256(out)
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_mul_ps(a: __m256, b: __m256) -> __m256 {
        let mut out = [0.0f32; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i] * b.0[i];
            i += 1;
        }
        __m256(out)
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_add_pd(a: __m256d, b: __m256d) -> __m256d {
        __m256d([a.0[0] + b.0[0], a.0[1] + b.0[1], a.0[2] + b.0[2], a.0[3] + b.0[3]])
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_sub_pd(a: __m256d, b: __m256d) -> __m256d {
        __m256d([a.0[0] - b.0[0], a.0[1] - b.0[1], a.0[2] - b.0[2], a.0[3] - b.0[3]])
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_mul_pd(a: __m256d, b: __m256d) -> __m256d {
        __m256d([a.0[0] * b.0[0], a.0[1] * b.0[1], a.0[2] * b.0[2], a.0[3] * b.0[3]])
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_div_pd(a: __m256d, b: __m256d) -> __m256d {
        __m256d([a.0[0] / b.0[0], a.0[1] / b.0[1], a.0[2] / b.0[2], a.0[3] / b.0[3]])
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_cvtps_epi32(a: __m256) -> __m256i {
        let mut out = [0i32; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = round_ties_even_i32(a.0[i]);
            i += 1;
        }
        from_i32x8(out)
    }
    #[inline]
    #[target_feature(enable = "avx")]
    pub fn _mm256_cvtepi32_ps(a: __m256i) -> __m256 {
        let v = i32x8(a);
        let mut out = [0.0f32; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = v[i] as f32;
            i += 1;
        }
        __m256(out)
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_add_epi32(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (i32x8(a), i32x8(b));
        let mut out = [0i32; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a[i].wrapping_add(b[i]);
            i += 1;
        }
        from_i32x8(out)
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_sub_epi32(a: __m256i, b: __m256i) -> __m256i {
        let (a, b) = (i32x8(a), i32x8(b));
        let mut out = [0i32; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a[i].wrapping_sub(b[i]);
            i += 1;
        }
        from_i32x8(out)
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    pub fn _mm256_add_epi64(a: __m256i, b: __m256i) -> __m256i {
        __m256i([
            a.0[0].wrapping_add(b.0[0]),
            a.0[1].wrapping_add(b.0[1]),
            a.0[2].wrapping_add(b.0[2]),
            a.0[3].wrapping_add(b.0[3]),
        ])
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm256_slli_epi32<const IMM8: i32>(a: __m256i) -> __m256i {
        let n = IMM8 as u32;
        if n > 31 {
            return _mm256_setzero_si256();
        }
        let v = i32x8(a);
        let mut out = [0i32; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = ((v[i] as u32) << n) as i32;
            i += 1;
        }
        from_i32x8(out)
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm256_srai_epi32<const IMM8: i32>(a: __m256i) -> __m256i {
        let n = if (IMM8 as u32) > 31 { 31 } else { IMM8 as u32 };
        let v = i32x8(a);
        let mut out = [0i32; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = v[i] >> n;
            i += 1;
        }
        from_i32x8(out)
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm256_slli_epi64<const IMM8: i32>(a: __m256i) -> __m256i {
        let n = IMM8 as u32;
        if n > 63 {
            return _mm256_setzero_si256();
        }
        __m256i([
            ((a.0[0] as u64) << n) as i64,
            ((a.0[1] as u64) << n) as i64,
            ((a.0[2] as u64) << n) as i64,
            ((a.0[3] as u64) << n) as i64,
        ])
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm256_srli_epi64<const IMM8: i32>(a: __m256i) -> __m256i {
        let n = IMM8 as u32;
        if n > 63 {
            return _mm256_setzero_si256();
        }
        __m256i([
            ((a.0[0] as u64) >> n) as i64,
            ((a.0[1] as u64) >> n) as i64,
            ((a.0[2] as u64) >> n) as i64,
            ((a.0[3] as u64) >> n) as i64,
        ])
    }

    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_castsi512_ps(a: __m512i) -> __m512 {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_castps_si512(a: __m512) -> __m512i {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_castsi512_pd(a: __m512i) -> __m512d {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_castpd_si512(a: __m512d) -> __m512i {
        unsafe { crate::mem::transmute(a) }
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_set1_ps(a: f32) -> __m512 {
        __m512([a; 16])
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_set1_pd(a: f64) -> __m512d {
        __m512d([a; 8])
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    #[rustc_legacy_const_generics(2)]
    pub fn _mm512_cmp_ps_mask<const IMM8: i32>(a: __m512, b: __m512) -> __mmask16 {
        bit_lanes!(16, u16, |i| cmp_pred_f64(a.0[i] as f64, b.0[i] as f64, IMM8))
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    #[rustc_legacy_const_generics(2)]
    pub fn _mm512_cmp_pd_mask<const IMM8: i32>(a: __m512d, b: __m512d) -> __mmask8 {
        bit_lanes!(8, u8, |i| cmp_pred_f64(a.0[i], b.0[i], IMM8))
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_add_ps(a: __m512, b: __m512) -> __m512 {
        let mut out = [0.0f32; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = a.0[i] + b.0[i];
            i += 1;
        }
        __m512(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_sub_ps(a: __m512, b: __m512) -> __m512 {
        let mut out = [0.0f32; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = a.0[i] - b.0[i];
            i += 1;
        }
        __m512(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_mul_ps(a: __m512, b: __m512) -> __m512 {
        let mut out = [0.0f32; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = a.0[i] * b.0[i];
            i += 1;
        }
        __m512(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_fmadd_ps(a: __m512, b: __m512, c: __m512) -> __m512 {
        let mut out = [0.0f32; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = ((a.0[i] as f64) * (b.0[i] as f64) + (c.0[i] as f64)) as f32;
            i += 1;
        }
        __m512(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_add_pd(a: __m512d, b: __m512d) -> __m512d {
        let mut out = [0.0f64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i] + b.0[i];
            i += 1;
        }
        __m512d(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_sub_pd(a: __m512d, b: __m512d) -> __m512d {
        let mut out = [0.0f64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i] - b.0[i];
            i += 1;
        }
        __m512d(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_mul_pd(a: __m512d, b: __m512d) -> __m512d {
        let mut out = [0.0f64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i] * b.0[i];
            i += 1;
        }
        __m512d(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_div_pd(a: __m512d, b: __m512d) -> __m512d {
        let mut out = [0.0f64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i] / b.0[i];
            i += 1;
        }
        __m512d(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_fmadd_pd(a: __m512d, b: __m512d, c: __m512d) -> __m512d {
        let mut out = [0.0f64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i] * b.0[i] + c.0[i];
            i += 1;
        }
        __m512d(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_mask_blend_pd(k: __mmask8, a: __m512d, b: __m512d) -> __m512d {
        let mut out = [0.0f64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = if bit_set!(k, i) { b.0[i] } else { a.0[i] };
            i += 1;
        }
        __m512d(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_mask_add_pd(src: __m512d, k: __mmask8, a: __m512d, b: __m512d) -> __m512d {
        let mut out = [0.0f64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = if bit_set!(k, i) { a.0[i] + b.0[i] } else { src.0[i] };
            i += 1;
        }
        __m512d(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_cvtps_epi32(a: __m512) -> __m512i {
        let mut out = [0i32; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = round_ties_even_i32(a.0[i]);
            i += 1;
        }
        from_i32x16(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_cvtepi32_ps(a: __m512i) -> __m512 {
        let v = i32x16(a);
        let mut out = [0.0f32; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = v[i] as f32;
            i += 1;
        }
        __m512(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_add_epi32(a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (i32x16(a), i32x16(b));
        let mut out = [0i32; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = a[i].wrapping_add(b[i]);
            i += 1;
        }
        from_i32x16(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_sub_epi32(a: __m512i, b: __m512i) -> __m512i {
        let (a, b) = (i32x16(a), i32x16(b));
        let mut out = [0i32; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = a[i].wrapping_sub(b[i]);
            i += 1;
        }
        from_i32x16(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    pub fn _mm512_add_epi64(a: __m512i, b: __m512i) -> __m512i {
        let mut out = [0i64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[i].wrapping_add(b.0[i]);
            i += 1;
        }
        __m512i(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm512_slli_epi32<const IMM8: u32>(a: __m512i) -> __m512i {
        if IMM8 > 31 {
            return _mm512_setzero_si512();
        }
        let v = i32x16(a);
        let mut out = [0i32; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = ((v[i] as u32) << IMM8) as i32;
            i += 1;
        }
        from_i32x16(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm512_srai_epi32<const IMM8: u32>(a: __m512i) -> __m512i {
        let n = if IMM8 > 31 { 31 } else { IMM8 };
        let v = i32x16(a);
        let mut out = [0i32; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = v[i] >> n;
            i += 1;
        }
        from_i32x16(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm512_slli_epi64<const IMM8: u32>(a: __m512i) -> __m512i {
        if IMM8 > 63 {
            return _mm512_setzero_si512();
        }
        let mut out = [0i64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = ((a.0[i] as u64) << IMM8) as i64;
            i += 1;
        }
        __m512i(out)
    }
    #[inline]
    #[target_feature(enable = "avx512f")]
    #[rustc_legacy_const_generics(1)]
    pub fn _mm512_srli_epi64<const IMM8: u32>(a: __m512i) -> __m512i {
        if IMM8 > 63 {
            return _mm512_setzero_si512();
        }
        let mut out = [0i64; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = ((a.0[i] as u64) >> IMM8) as i64;
            i += 1;
        }
        __m512i(out)
    }
}

#[cfg(target_arch = "aarch64")]
pub mod aarch64 {
    #![allow(non_camel_case_types)]
    use crate::clone::Clone;
    use crate::marker::Copy;

    /// Stage 0 register-resident vectors: `asm!` operands carry values instead of pointers,
    /// so consecutive intrinsics stay in the vector file and never touch the stack.
    #[cfg(eko_stage0_repr_simd)]
    mod stage0_vreg {
        // The lane bytes are only ever moved as a whole through `transmute_copy`.
        #[repr(simd)]
        #[derive(Copy, Clone)]
        #[allow(dead_code)]
        pub(super) struct V16([u8; 16]);

        #[repr(simd)]
        #[derive(Copy, Clone)]
        #[allow(dead_code)]
        pub(super) struct V8([u8; 8]);

        #[inline(always)]
        pub(super) unsafe fn to_v16<T>(v: T) -> V16 {
            const { assert!(crate::mem::size_of::<T>() == 16); }
            unsafe { crate::mem::transmute_copy(&v) }
        }

        #[inline(always)]
        pub(super) unsafe fn from_v16<T>(v: V16) -> T {
            const { assert!(crate::mem::size_of::<T>() == 16); }
            unsafe { crate::mem::transmute_copy(&v) }
        }

        #[inline(always)]
        pub(super) unsafe fn from_v8<T>(v: V8) -> T {
            const { assert!(crate::mem::size_of::<T>() == 8); }
            unsafe { crate::mem::transmute_copy(&v) }
        }
    }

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
        int8x16_t: [i8; 16], align 16;
        int16x4_t: [i16; 4], align 8;
        uint16x4_t: [u16; 4], align 8;
        int32x2_t: [i32; 2], align 8;
        uint32x2_t: [u32; 2], align 8;
        float32x2_t: [f32; 2], align 8;
        uint64x1_t: [u64; 1], align 8;
        int64x1_t: [i64; 1], align 8;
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
        poly8x8_t: [u8; 8], align 8;
        poly8x16_t: [u8; 16], align 16;
        poly16x4_t: [u16; 4], align 8;
        poly16x8_t: [u16; 8], align 16;
        poly64x1_t: [u64; 1], align 8;
        poly64x2_t: [u64; 2], align 16;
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
        uint16x8x2_t: uint16x8_t;
        int16x8x2_t: int16x8_t;
        float32x2x2_t: float32x2_t;
        float32x4x2_t: float32x4_t;
        float64x2x2_t: float64x2_t;
        int32x2x2_t: int32x2_t;
        int8x8x2_t: int8x8_t;
        int8x16x2_t: int8x16_t;
        uint8x8x2_t: uint8x8_t;
        uint8x16x2_t: uint8x16_t;
        poly8x8x2_t: poly8x8_t;
        poly8x16x2_t: poly8x16_t;
        int16x4x2_t: int16x4_t;
        uint16x4x2_t: uint16x4_t;
        poly16x4x2_t: poly16x4_t;
        poly16x8x2_t: poly16x8_t;
        int32x4x2_t: int32x4_t;
        uint32x2x2_t: uint32x2_t;
        uint32x4x2_t: uint32x4_t;
        int64x1x2_t: int64x1_t;
        int64x2x2_t: int64x2_t;
        uint64x1x2_t: uint64x1_t;
        uint64x2x2_t: uint64x2_t;
        poly64x1x2_t: poly64x1_t;
        poly64x2x2_t: poly64x2_t;
        float64x1x2_t: float64x1_t;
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
        int8x8x3_t: int8x8_t;
        int8x16x3_t: int8x16_t;
        uint8x8x3_t: uint8x8_t;
        uint8x16x3_t: uint8x16_t;
        poly8x8x3_t: poly8x8_t;
        poly8x16x3_t: poly8x16_t;
        int16x4x3_t: int16x4_t;
        int16x8x3_t: int16x8_t;
        uint16x4x3_t: uint16x4_t;
        uint16x8x3_t: uint16x8_t;
        poly16x4x3_t: poly16x4_t;
        poly16x8x3_t: poly16x8_t;
        int32x2x3_t: int32x2_t;
        int32x4x3_t: int32x4_t;
        uint32x2x3_t: uint32x2_t;
        uint32x4x3_t: uint32x4_t;
        float32x2x3_t: float32x2_t;
        int64x1x3_t: int64x1_t;
        int64x2x3_t: int64x2_t;
        uint64x1x3_t: uint64x1_t;
        uint64x2x3_t: uint64x2_t;
        poly64x1x3_t: poly64x1_t;
        poly64x2x3_t: poly64x2_t;
        float64x1x3_t: float64x1_t;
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
        uint16x8x4_t: uint16x8_t;
        int16x8x4_t: int16x8_t;
        uint8x16x4_t: uint8x16_t;
        int8x16x4_t: int8x16_t;
        float32x4x4_t: float32x4_t;
        float64x2x4_t: float64x2_t;
        int8x8x4_t: int8x8_t;
        uint8x8x4_t: uint8x8_t;
        poly8x8x4_t: poly8x8_t;
        poly8x16x4_t: poly8x16_t;
        int16x4x4_t: int16x4_t;
        uint16x4x4_t: uint16x4_t;
        poly16x4x4_t: poly16x4_t;
        poly16x8x4_t: poly16x8_t;
        int32x2x4_t: int32x2_t;
        int32x4x4_t: int32x4_t;
        uint32x2x4_t: uint32x2_t;
        uint32x4x4_t: uint32x4_t;
        float32x2x4_t: float32x2_t;
        int64x1x4_t: int64x1_t;
        int64x2x4_t: int64x2_t;
        uint64x1x4_t: uint64x1_t;
        uint64x2x4_t: uint64x2_t;
        poly64x1x4_t: poly64x1_t;
        poly64x2x4_t: poly64x2_t;
        float64x1x4_t: float64x1_t;
    }

    /// Lane-wise unary and binary operations: one loop each.
    macro_rules! lanes {
        ($n:expr, $out:ident, |$i:ident| $body:expr) => {{
            let mut out = [0; $n];
            let mut $i = 0;
            while $i < $n {
                out[$i] = $body;
                $i += 1;
            }
            $out(out)
        }};
    }

    macro_rules! lanes_f32 {
        ($n:expr, $out:ident, |$i:ident| $body:expr) => {{
            let mut out = [0.0f32; $n];
            let mut $i = 0;
            while $i < $n {
                out[$i] = $body;
                $i += 1;
            }
            $out(out)
        }};
    }

    pub fn vdup_n_u8(value: u8) -> uint8x8_t {
        uint8x8_t([value; 8])
    }
    pub fn vdupq_n_u8(value: u8) -> uint8x16_t {
        uint8x16_t([value; 16])
    }
    pub fn vdupq_n_s16(value: i16) -> int16x8_t {
        int16x8_t([value; 8])
    }

    /// Reads 8 bytes. `ptr` need not be aligned.
    #[inline(always)]
    pub unsafe fn vld1_u8(ptr: *const u8) -> uint8x8_t {
        uint8x8_t(unsafe { crate::ptr::read_unaligned(ptr as *const [u8; 8]) })
    }
    /// Reads 16 bytes. `ptr` need not be aligned.
    #[inline(always)]
    pub unsafe fn vld1q_u8(ptr: *const u8) -> uint8x16_t {
        uint8x16_t(unsafe { crate::ptr::read_unaligned(ptr as *const [u8; 16]) })
    }
    /// Writes 8 bytes. `ptr` need not be aligned.
    #[inline(always)]
    pub unsafe fn vst1_u8(ptr: *mut u8, value: uint8x8_t) {
        unsafe { crate::ptr::write_unaligned(ptr as *mut [u8; 8], value.0) }
    }
    /// Writes 16 bytes. `ptr` need not be aligned.
    #[inline(always)]
    pub unsafe fn vst1q_u8(ptr: *mut u8, value: uint8x16_t) {
        unsafe { crate::ptr::write_unaligned(ptr as *mut [u8; 16], value.0) }
    }

    // CRC instructions consume the low bits of the input first, without complementing the CRC.
    fn crc32(mut crc: u32, mut data: u64, bits: u32, polynomial: u32) -> u32 {
        let mut i = 0;
        while i < bits {
            let bit = (crc ^ data as u32) & 1;
            crc = (crc >> 1) ^ if bit != 0 { polynomial } else { 0 };
            data >>= 1;
            i += 1;
        }
        crc
    }

    #[inline]
    #[target_feature(enable = "crc")]
    pub unsafe fn __crc32b(crc: u32, data: u8) -> u32 {
        crc32(crc, data as u64, 8, 0xEDB8_8320)
    }

    #[inline]
    #[target_feature(enable = "crc")]
    pub unsafe fn __crc32h(crc: u32, data: u16) -> u32 {
        crc32(crc, data as u64, 16, 0xEDB8_8320)
    }

    #[inline]
    #[target_feature(enable = "crc")]
    pub unsafe fn __crc32w(crc: u32, data: u32) -> u32 {
        crc32(crc, data as u64, 32, 0xEDB8_8320)
    }

    #[inline]
    #[target_feature(enable = "crc")]
    pub unsafe fn __crc32d(crc: u32, data: u64) -> u32 {
        crc32(crc, data as u64, 64, 0xEDB8_8320)
    }

    #[inline]
    #[target_feature(enable = "crc")]
    pub unsafe fn __crc32cb(crc: u32, data: u8) -> u32 {
        crc32(crc, data as u64, 8, 0x82F6_3B78)
    }

    #[inline]
    #[target_feature(enable = "crc")]
    pub unsafe fn __crc32ch(crc: u32, data: u16) -> u32 {
        crc32(crc, data as u64, 16, 0x82F6_3B78)
    }

    #[inline]
    #[target_feature(enable = "crc")]
    pub unsafe fn __crc32cw(crc: u32, data: u32) -> u32 {
        crc32(crc, data as u64, 32, 0x82F6_3B78)
    }

    #[inline]
    #[target_feature(enable = "crc")]
    pub unsafe fn __crc32cd(crc: u32, data: u64) -> u32 {
        crc32(crc, data as u64, 64, 0x82F6_3B78)
    }

    /// Reads four 32-bit lanes. `ptr` need not be aligned.
    #[inline]
    #[target_feature(enable = "neon")]
    pub unsafe fn vld1q_u32(ptr: *const u32) -> uint32x4_t {
        uint32x4_t(unsafe { crate::ptr::read_unaligned(ptr as *const [u32; 4]) })
    }

    /// Writes four 32-bit lanes. `ptr` need not be aligned.
    #[inline]
    #[target_feature(enable = "neon")]
    pub unsafe fn vst1q_u32(ptr: *mut u32, value: uint32x4_t) {
        unsafe { crate::ptr::write_unaligned(ptr as *mut [u32; 4], value.0) }
    }

    #[inline]
    #[target_feature(enable = "neon")]
    pub fn vrev32q_u8(a: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| a.0[i ^ 3])
    }

    // Four SHA-256 rounds, with the message words already added to their round constants.
    fn sha256_rounds(mut abcd: [u32; 4], mut efgh: [u32; 4], wk: [u32; 4]) -> ([u32; 4], [u32; 4]) {
        let mut i = 0;
        while i < 4 {
            let [a, b, c, d] = abcd;
            let [e, f, g, h] = efgh;
            let sum0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let sum1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t1 = h.wrapping_add(sum1).wrapping_add(ch).wrapping_add(wk[i]);
            let t2 = sum0.wrapping_add(maj);
            abcd = [t1.wrapping_add(t2), a, b, c];
            efgh = [d.wrapping_add(t1), e, f, g];
            i += 1;
        }
        (abcd, efgh)
    }

    #[inline]
    #[target_feature(enable = "neon,sha2")]
    pub fn vsha256hq_u32(abcd: uint32x4_t, efgh: uint32x4_t, wk: uint32x4_t) -> uint32x4_t {
        let result: uint32x4_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "sha256h {q0:v}.4s, {q1:v}.4s, {q2:v}.4s",
                    q0 = inout(vreg) stage0_vreg::to_v16(abcd) => out,
                    q1 = in(vreg) stage0_vreg::to_v16(efgh),
                    q2 = in(vreg) stage0_vreg::to_v16(wk),
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = abcd.0;
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{out}]",
                    "ldr {q1:q}, [{efgh}]",
                    "ldr {q2:q}, [{wk}]",
                    "sha256h {q0:q}, {q1:q}, {q2:v}.4s",
                    "str {q0:q}, [{out}]",
                    out = in(reg) out.as_mut_ptr(),
                    efgh = in(reg) efgh.0.as_ptr(),
                    wk = in(reg) wk.0.as_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    q2 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint32x4_t(out);
        }
        result
    }

    #[inline]
    #[target_feature(enable = "neon,sha2")]
    pub fn vsha256h2q_u32(efgh: uint32x4_t, abcd: uint32x4_t, wk: uint32x4_t) -> uint32x4_t {
        let result: uint32x4_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "sha256h2 {q0:v}.4s, {q1:v}.4s, {q2:v}.4s",
                    q0 = inout(vreg) stage0_vreg::to_v16(efgh) => out,
                    q1 = in(vreg) stage0_vreg::to_v16(abcd),
                    q2 = in(vreg) stage0_vreg::to_v16(wk),
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = efgh.0;
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{out}]",
                    "ldr {q1:q}, [{abcd}]",
                    "ldr {q2:q}, [{wk}]",
                    "sha256h2 {q0:q}, {q1:q}, {q2:v}.4s",
                    "str {q0:q}, [{out}]",
                    out = in(reg) out.as_mut_ptr(),
                    abcd = in(reg) abcd.0.as_ptr(),
                    wk = in(reg) wk.0.as_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    q2 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint32x4_t(out);
        }
        result
    }

    #[inline]
    #[target_feature(enable = "neon,sha2")]
    pub fn vsha256su0q_u32(w0_3: uint32x4_t, w4_7: uint32x4_t) -> uint32x4_t {
        let result: uint32x4_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "sha256su0 {q0:v}.4s, {q1:v}.4s",
                    q0 = inout(vreg) stage0_vreg::to_v16(w0_3) => out,
                    q1 = in(vreg) stage0_vreg::to_v16(w4_7),
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = w0_3.0;
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{out}]",
                    "ldr {q1:q}, [{w4_7}]",
                    "sha256su0 {q0:v}.4s, {q1:v}.4s",
                    "str {q0:q}, [{out}]",
                    out = in(reg) out.as_mut_ptr(),
                    w4_7 = in(reg) w4_7.0.as_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint32x4_t(out);
        }
        result
    }

    #[inline]
    #[target_feature(enable = "neon,sha2")]
    pub fn vsha256su1q_u32(tw0_3: uint32x4_t, w8_11: uint32x4_t, w12_15: uint32x4_t) -> uint32x4_t {
        let result: uint32x4_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "sha256su1 {q0:v}.4s, {q1:v}.4s, {q2:v}.4s",
                    q0 = inout(vreg) stage0_vreg::to_v16(tw0_3) => out,
                    q1 = in(vreg) stage0_vreg::to_v16(w8_11),
                    q2 = in(vreg) stage0_vreg::to_v16(w12_15),
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = tw0_3.0;
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{out}]",
                    "ldr {q1:q}, [{w8_11}]",
                    "ldr {q2:q}, [{w12_15}]",
                    "sha256su1 {q0:v}.4s, {q1:v}.4s, {q2:v}.4s",
                    "str {q0:q}, [{out}]",
                    out = in(reg) out.as_mut_ptr(),
                    w8_11 = in(reg) w8_11.0.as_ptr(),
                    w12_15 = in(reg) w12_15.0.as_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    q2 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint32x4_t(out);
        }
        result
    }

    pub fn vceq_u8(a: uint8x8_t, b: uint8x8_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| if a.0[i] == b.0[i] { 0xff } else { 0 })
    }
    #[inline(always)]
    pub fn vceqq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        let result: uint8x16_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "cmeq {out:v}.16b, {a:v}.16b, {b:v}.16b",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    b = in(vreg) stage0_vreg::to_v16(b),
                    out = lateout(vreg) out,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = [0u8; 16];
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "ldr {q1:q}, [{b}]",
                    "cmeq {q0:v}.16b, {q0:v}.16b, {q1:v}.16b",
                    "str {q0:q}, [{out}]",
                    a = in(reg) a.0.as_ptr(),
                    b = in(reg) b.0.as_ptr(),
                    out = in(reg) out.as_mut_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x16_t(out);
        }
        result
    }
    /// All ones in each lane that is negative.
    pub fn vcltz_s8(a: int8x8_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| if a.0[i] < 0 { 0xff } else { 0 })
    }
    /// All ones in each lane that is zero or positive.
    pub fn vcgez_s8(a: int8x8_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| if a.0[i] >= 0 { 0xff } else { 0 })
    }

    pub fn vorr_u8(a: uint8x8_t, b: uint8x8_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| a.0[i] | b.0[i])
    }
    #[inline(always)]
    pub fn vorrq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        unsafe {
            let a = crate::mem::transmute::<uint8x16_t, [u64; 2]>(a);
            let b = crate::mem::transmute::<uint8x16_t, [u64; 2]>(b);
            crate::mem::transmute::<[u64; 2], uint8x16_t>([a[0] | b[0], a[1] | b[1]])
        }
    }
    #[inline(always)]
    pub fn vandq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        unsafe {
            let a = crate::mem::transmute::<uint8x16_t, [u64; 2]>(a);
            let b = crate::mem::transmute::<uint8x16_t, [u64; 2]>(b);
            crate::mem::transmute::<[u64; 2], uint8x16_t>([a[0] & b[0], a[1] & b[1]])
        }
    }

    /// Pairwise maximum: the low half takes adjacent pairs of `a`, the high half adjacent pairs of `b`.
    pub fn vpmaxq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| {
            let from = if i < 8 { &a.0 } else { &b.0 };
            let (x, y) = (from[(i % 8) * 2], from[(i % 8) * 2 + 1]);
            if x < y {
                y
            } else {
                x
            }
        })
    }

    // Reinterpretations keep the bytes as they sit in memory.
    pub fn vreinterpret_s8_u8(a: uint8x8_t) -> int8x8_t {
        lanes!(8, int8x8_t, |i| a.0[i] as i8)
    }
    pub fn vreinterpret_u64_u8(a: uint8x8_t) -> uint64x1_t {
        uint64x1_t([u64::from_ne_bytes(a.0)])
    }
    pub fn vreinterpretq_u16_u8(a: uint8x16_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| u16::from_ne_bytes([a.0[i * 2], a.0[i * 2 + 1]]))
    }
    pub fn vreinterpretq_u64_u8(a: uint8x16_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| {
            let b = &a.0;
            let at = i * 8;
            u64::from_ne_bytes([
                b[at],
                b[at + 1],
                b[at + 2],
                b[at + 3],
                b[at + 4],
                b[at + 5],
                b[at + 6],
                b[at + 7],
            ])
        })
    }

    /// Each 16-bit lane shifted right by `N` and narrowed to its low 8 bits. Called as `vshrn_n_u16::<N>(a)` or `vshrn_n_u16(a, N)`.
    #[rustc_legacy_const_generics(1)]
    #[inline(always)]
    pub unsafe fn vshrn_n_u16<const N: i32>(a: uint16x8_t) -> uint8x8_t {
        const { assert!(N >= 1 && N <= 8); }
        let result: uint8x8_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V8;
            unsafe {
                crate::arch::asm!(
                    "shrn {out:v}.8b, {a:v}.8h, #{n}",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    out = lateout(vreg) out,
                    n = const N,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v8(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = [0u8; 8];
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "shrn {q0:v}.8b, {q0:v}.8h, #{n}",
                    "str {q0:d}, [{out}]",
                    a = in(reg) a.0.as_ptr(),
                    out = in(reg) out.as_mut_ptr(),
                    q0 = out(vreg) _,
                    n = const N,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x8_t(out);
        }
        result
    }
    /// Called as `vget_lane_u64::<LANE>(v)` or `vget_lane_u64(v, LANE)`.
    #[rustc_legacy_const_generics(1)]
    pub fn vget_lane_u64<const LANE: i32>(v: uint64x1_t) -> u64 {
        v.0[LANE as usize]
    }
    /// Called as `vgetq_lane_u64::<LANE>(v)` or `vgetq_lane_u64(v, LANE)`.
    #[rustc_legacy_const_generics(1)]
    pub fn vgetq_lane_u64<const LANE: i32>(v: uint64x2_t) -> u64 {
        v.0[LANE as usize]
    }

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
        lanes!(8, uint8x8_t, |i| if a.0[i] <= 0 {
            0
        } else if a.0[i] >= 255 {
            255
        } else {
            a.0[i] as u8
        })
    }
    pub fn vreinterpretq_s16_u16(a: uint16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i] as i16)
    }
    pub fn vrhadd_u8(a: uint8x8_t, b: uint8x8_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| (((a.0[i] as u16) + (b.0[i] as u16) + 1) >> 1) as u8)
    }
    pub unsafe fn vrshrn_n_u16(a: uint16x8_t, n: i32) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| (((a.0[i] as u32) + (1u32 << ((n - 1) as u32))) >> (n as u32))
            as u8)
    }
    pub unsafe fn vshrq_n_s16(a: int16x8_t, n: i32) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i] >> (n as i16))
    }

    #[inline(always)]
    pub unsafe fn veorq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        unsafe {
            let a = crate::mem::transmute::<uint8x16_t, [u64; 2]>(a);
            let b = crate::mem::transmute::<uint8x16_t, [u64; 2]>(b);
            crate::mem::transmute::<[u64; 2], uint8x16_t>([a[0] ^ b[0], a[1] ^ b[1]])
        }
    }
    pub unsafe fn vmovq_n_u8(value: u8) -> uint8x16_t {
        uint8x16_t([value; 16])
    }
    pub unsafe fn vqsubq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] > b.0[i] { a.0[i] - b.0[i] } else { 0 })
    }
    #[inline(always)]
    pub unsafe fn vqtbl1q_u8(t: uint8x16_t, idx: uint8x16_t) -> uint8x16_t {
        let result: uint8x16_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "tbl {out:v}.16b, {{{t:v}.16b}}, {idx:v}.16b",
                    t = in(vreg) stage0_vreg::to_v16(t),
                    idx = in(vreg) stage0_vreg::to_v16(idx),
                    out = lateout(vreg) out,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = [0u8; 16];
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{t}]",
                    "ldr {q1:q}, [{idx}]",
                    "tbl {q0:v}.16b, {{{q0:v}.16b}}, {q1:v}.16b",
                    "str {q0:q}, [{out}]",
                    t = in(reg) t.0.as_ptr(),
                    idx = in(reg) idx.0.as_ptr(),
                    out = in(reg) out.as_mut_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x16_t(out);
        }
        result
    }
    #[inline(always)]
    pub unsafe fn vmaxvq_u8(a: uint8x16_t) -> u8 {
        let result: u8;
        #[cfg(eko_stage0_repr_simd)]
        {
            let res: u32;
            unsafe {
                crate::arch::asm!(
                    "umaxv {tmp:b}, {a:v}.16b",
                    "umov {res:w}, {tmp:v}.b[0]",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    tmp = out(vreg) _,
                    res = out(reg) res,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = res as u8;
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let res: u32;
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "umaxv {q0:b}, {q0:v}.16b",
                    "umov {res:w}, {q0:v}.b[0]",
                    a = in(reg) a.0.as_ptr(),
                    q0 = out(vreg) _,
                    res = out(reg) res,
                    options(nostack, preserves_flags),
                );
            }
            result = res as u8;
        }
        result
    }
    #[rustc_legacy_const_generics(1)]
    #[inline(always)]
    pub unsafe fn vshrq_n_u8<const N: i32>(a: uint8x16_t) -> uint8x16_t {
        const { assert!(N >= 1 && N <= 8); }
        if N == 8 {
            return uint8x16_t([0; 16]);
        }
        let result: uint8x16_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "ushr {out:v}.16b, {a:v}.16b, #{n}",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    out = lateout(vreg) out,
                    n = const N,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = [0u8; 16];
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "ushr {q0:v}.16b, {q0:v}.16b, #{n}",
                    "str {q0:q}, [{out}]",
                    a = in(reg) a.0.as_ptr(),
                    out = in(reg) out.as_mut_ptr(),
                    q0 = out(vreg) _,
                    n = const N,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x16_t(out);
        }
        result
    }
    /// Each lane is all ones where `a & b` is not zero there, zero elsewhere.
    #[inline(always)]
    pub unsafe fn vtstq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        let result: uint8x16_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "cmtst {out:v}.16b, {a:v}.16b, {b:v}.16b",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    b = in(vreg) stage0_vreg::to_v16(b),
                    out = lateout(vreg) out,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = [0u8; 16];
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "ldr {q1:q}, [{b}]",
                    "cmtst {q0:v}.16b, {q0:v}.16b, {q1:v}.16b",
                    "str {q0:q}, [{out}]",
                    a = in(reg) a.0.as_ptr(),
                    b = in(reg) b.0.as_ptr(),
                    out = in(reg) out.as_mut_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x16_t(out);
        }
        result
    }
    #[inline(always)]
    pub unsafe fn vmvnq_u8(a: uint8x16_t) -> uint8x16_t {
        unsafe {
            let a = crate::mem::transmute::<uint8x16_t, [u64; 2]>(a);
            crate::mem::transmute::<[u64; 2], uint8x16_t>([!a[0], !a[1]])
        }
    }
    /// Table lookup that keeps the lane of `a` where the index is out of range.
    #[inline(always)]
    pub unsafe fn vqtbx1q_u8(a: uint8x16_t, t: uint8x16_t, idx: uint8x16_t) -> uint8x16_t {
        let result: uint8x16_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "tbx {io:v}.16b, {{{t:v}.16b}}, {idx:v}.16b",
                    io = inout(vreg) stage0_vreg::to_v16(a) => out,
                    t = in(vreg) stage0_vreg::to_v16(t),
                    idx = in(vreg) stage0_vreg::to_v16(idx),
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = a.0;
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{out}]",
                    "ldr {q1:q}, [{t}]",
                    "ldr {q2:q}, [{idx}]",
                    "tbx {q0:v}.16b, {{{q1:v}.16b}}, {q2:v}.16b",
                    "str {q0:q}, [{out}]",
                    out = in(reg) out.as_mut_ptr(),
                    t = in(reg) t.0.as_ptr(),
                    idx = in(reg) idx.0.as_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    q2 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x16_t(out);
        }
        result
    }
    #[inline(always)]
    pub unsafe fn vcgeq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        let result: uint8x16_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "cmhs {out:v}.16b, {a:v}.16b, {b:v}.16b",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    b = in(vreg) stage0_vreg::to_v16(b),
                    out = lateout(vreg) out,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = [0u8; 16];
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "ldr {q1:q}, [{b}]",
                    "cmhs {q0:v}.16b, {q0:v}.16b, {q1:v}.16b",
                    "str {q0:q}, [{out}]",
                    a = in(reg) a.0.as_ptr(),
                    b = in(reg) b.0.as_ptr(),
                    out = in(reg) out.as_mut_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x16_t(out);
        }
        result
    }
    /// Adds neighbouring lanes: the low half of the result from `a`, the high half from `b`.
    #[inline(always)]
    pub unsafe fn vpaddq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        let result: uint8x16_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "addp {out:v}.16b, {a:v}.16b, {b:v}.16b",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    b = in(vreg) stage0_vreg::to_v16(b),
                    out = lateout(vreg) out,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = [0u8; 16];
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "ldr {q1:q}, [{b}]",
                    "addp {q0:v}.16b, {q0:v}.16b, {q1:v}.16b",
                    "str {q0:q}, [{out}]",
                    a = in(reg) a.0.as_ptr(),
                    b = in(reg) b.0.as_ptr(),
                    out = in(reg) out.as_mut_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x16_t(out);
        }
        result
    }
    /// `N` is the lane of `a` the result starts at, 0 to 15, as the instruction's immediate.
    #[rustc_legacy_const_generics(2)]
    #[inline(always)]
    pub unsafe fn vextq_u8<const N: i32>(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        const { assert!(N >= 0 && N < 16); }
        let result: uint8x16_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "ext {out:v}.16b, {a:v}.16b, {b:v}.16b, #{n}",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    b = in(vreg) stage0_vreg::to_v16(b),
                    out = lateout(vreg) out,
                    n = const N,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = [0u8; 16];
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "ldr {q1:q}, [{b}]",
                    "ext {q0:v}.16b, {q0:v}.16b, {q1:v}.16b, #{n}",
                    "str {q0:q}, [{out}]",
                    a = in(reg) a.0.as_ptr(),
                    b = in(reg) b.0.as_ptr(),
                    out = in(reg) out.as_mut_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    n = const N,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x16_t(out);
        }
        result
    }
    pub unsafe fn vsubq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| a.0[i].wrapping_sub(b.0[i]))
    }
    #[inline(always)]
    pub unsafe fn vcleq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        let result: uint8x16_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "cmhs {out:v}.16b, {b:v}.16b, {a:v}.16b",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    b = in(vreg) stage0_vreg::to_v16(b),
                    out = lateout(vreg) out,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = [0u8; 16];
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "ldr {q1:q}, [{b}]",
                    "cmhs {q0:v}.16b, {q1:v}.16b, {q0:v}.16b",
                    "str {q0:q}, [{out}]",
                    a = in(reg) a.0.as_ptr(),
                    b = in(reg) b.0.as_ptr(),
                    out = in(reg) out.as_mut_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x16_t(out);
        }
        result
    }
    /// `a & !b`.
    #[inline(always)]
    pub unsafe fn vbicq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        unsafe {
            let a = crate::mem::transmute::<uint8x16_t, [u64; 2]>(a);
            let b = crate::mem::transmute::<uint8x16_t, [u64; 2]>(b);
            crate::mem::transmute::<[u64; 2], uint8x16_t>([a[0] & !b[0], a[1] & !b[1]])
        }
    }
    /// The 64-bit polynomial lane and its 128-bit product, as in `core::arch::aarch64`.
    pub type p64 = u64;
    pub type p128 = u128;
    pub type poly64_t = u64;
    pub type poly128_t = u128;
    /// Carry-less (GF(2)) multiplication of two 64-bit polynomials.
    #[inline(always)]
    pub fn vmull_p64(a: p64, b: p64) -> p128 {
        let result: p128;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "fmov {q0:d}, {a}",
                    "fmov {q1:d}, {b}",
                    "pmull {q0:v}.1q, {q0:v}.1d, {q1:v}.1d",
                    a = in(reg) a,
                    b = in(reg) b,
                    q0 = out(vreg) out,
                    q1 = out(vreg) _,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out: u128 = 0;
            unsafe {
                crate::arch::asm!(
                    "fmov {q0:d}, {a}",
                    "fmov {q1:d}, {b}",
                    "pmull {q0:v}.1q, {q0:v}.1d, {q1:v}.1d",
                    "str {q0:q}, [{out}]",
                    a = in(reg) a,
                    b = in(reg) b,
                    out = in(reg) (&mut out as *mut u128 as *mut u8),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = out;
        }
        result
    }

    // f32 NEON operations
    pub fn vdupq_n_f32(value: f32) -> float32x4_t {
        float32x4_t([value; 4])
    }
    pub fn vdup_n_f32(value: f32) -> float32x2_t {
        float32x2_t([value; 2])
    }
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
            float32x2_t([crate::ptr::read_unaligned(ptr), crate::ptr::read_unaligned(ptr.add(1))])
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
    pub fn vfmaq_lane_f32(
        a: float32x4_t,
        b: float32x4_t,
        v: float32x2_t,
        lane: i32,
    ) -> float32x4_t {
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
    pub fn vgetq_lane_f32(v: float32x4_t, lane: i32) -> f32 {
        v.0[lane as usize]
    }
    pub fn vget_lane_f32(v: float32x2_t, lane: i32) -> f32 {
        v.0[lane as usize]
    }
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
            if k < 4 {
                a.0[k]
            } else {
                b.0[k - 4]
            }
        })
    }
    pub fn vext_f32(a: float32x2_t, b: float32x2_t, n: i32) -> float32x2_t {
        lanes_f32!(2, float32x2_t, |i| {
            let k = (n as usize) + i;
            if k < 2 {
                a.0[k]
            } else {
                b.0[k - 2]
            }
        })
    }
    pub fn vrev64q_f32(a: float32x4_t) -> float32x4_t {
        float32x4_t([a.0[1], a.0[0], a.0[3], a.0[2]])
    }
    pub fn vget_low_f32(a: float32x4_t) -> float32x2_t {
        float32x2_t([a.0[0], a.0[1]])
    }
    pub fn vget_high_f32(a: float32x4_t) -> float32x2_t {
        float32x2_t([a.0[2], a.0[3]])
    }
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
            int32x2_t([crate::ptr::read_unaligned(ptr), crate::ptr::read_unaligned(ptr.add(1))])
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

    pub fn vdupq_n_s32(value: i32) -> int32x4_t {
        int32x4_t([value; 4])
    }
    pub fn vdup_n_s32(value: i32) -> int32x2_t {
        int32x2_t([value; 2])
    }
    pub fn vdupq_n_u32(value: u32) -> uint32x4_t {
        uint32x4_t([value; 4])
    }
    pub fn vdup_n_u32(value: u32) -> uint32x2_t {
        uint32x2_t([value; 2])
    }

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
            if k < 4 {
                a.0[k]
            } else {
                b.0[k - 4]
            }
        })
    }
    pub fn vextq_s16(a: int16x8_t, b: int16x8_t, n: i32) -> int16x8_t {
        lanes!(8, int16x8_t, |i| {
            let k = (n as usize) + i;
            if k < 8 {
                a.0[k]
            } else {
                b.0[k - 8]
            }
        })
    }

    pub fn vgetq_lane_s32(v: int32x4_t, lane: i32) -> i32 {
        v.0[lane as usize]
    }
    pub fn vget_lane_s32(v: int32x2_t, lane: i32) -> i32 {
        v.0[lane as usize]
    }
    pub fn vrev64q_s32(a: int32x4_t) -> int32x4_t {
        int32x4_t([a.0[1], a.0[0], a.0[3], a.0[2]])
    }
    pub fn vcombine_s32(a: int32x2_t, b: int32x2_t) -> int32x4_t {
        int32x4_t([a.0[0], a.0[1], b.0[0], b.0[1]])
    }
    pub fn vget_high_s32(a: int32x4_t) -> int32x2_t {
        int32x2_t([a.0[2], a.0[3]])
    }
    pub fn vget_low_s32(a: int32x4_t) -> int32x2_t {
        int32x2_t([a.0[0], a.0[1]])
    }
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
            let s = b.0[i];
            if s >= 32 || s <= -32 {
                0
            } else if s >= 0 {
                a.0[i] << (s as u32)
            } else {
                a.0[i] >> ((-s) as u32)
            }
        })
    }
    #[inline]
    #[rustc_legacy_const_generics(1)]
    pub fn vshrq_n_s32<const N: i32>(a: int32x4_t) -> int32x4_t {
        const {
            assert!(N >= 1 && N <= 32);
        }
        lanes!(4, int32x4_t, |i| if N == 32 { a.0[i] >> 31 } else { a.0[i] >> (N as u32) })
    }
    #[inline]
    #[rustc_legacy_const_generics(1)]
    pub fn vshlq_n_s32<const N: i32>(a: int32x4_t) -> int32x4_t {
        const {
            assert!(N >= 0 && N < 32);
        }
        lanes!(4, int32x4_t, |i| a.0[i].wrapping_shl(N as u32))
    }
    #[inline]
    #[rustc_legacy_const_generics(1)]
    pub fn vshlq_n_u64<const N: i32>(a: uint64x2_t) -> uint64x2_t {
        const {
            assert!(N >= 0 && N < 64);
        }
        lanes!(2, uint64x2_t, |i| a.0[i] << (N as u32))
    }
    #[inline]
    #[rustc_legacy_const_generics(1)]
    pub fn vshrq_n_s64<const N: i32>(a: int64x2_t) -> int64x2_t {
        const {
            assert!(N >= 1 && N <= 64);
        }
        lanes!(2, int64x2_t, |i| if N == 64 { a.0[i] >> 63 } else { a.0[i] >> (N as u32) })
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
    #[inline]
    #[target_feature(enable = "neon")]
    pub fn vaddq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| a.0[i].wrapping_add(b.0[i]))
    }
    #[inline]
    #[target_feature(enable = "neon")]
    pub fn vaddq_u64(a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| a.0[i].wrapping_add(b.0[i]))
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

    #[inline(always)]
    pub fn vcltq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        let result: uint8x16_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "cmhi {out:v}.16b, {b:v}.16b, {a:v}.16b",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    b = in(vreg) stage0_vreg::to_v16(b),
                    out = lateout(vreg) out,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = [0u8; 16];
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "ldr {q1:q}, [{b}]",
                    "cmhi {q0:v}.16b, {q1:v}.16b, {q0:v}.16b",
                    "str {q0:q}, [{out}]",
                    a = in(reg) a.0.as_ptr(),
                    b = in(reg) b.0.as_ptr(),
                    out = in(reg) out.as_mut_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x16_t(out);
        }
        result
    }
    #[inline(always)]
    pub fn vcgtq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        let result: uint8x16_t;
        #[cfg(eko_stage0_repr_simd)]
        {
            let out: stage0_vreg::V16;
            unsafe {
                crate::arch::asm!(
                    "cmhi {out:v}.16b, {a:v}.16b, {b:v}.16b",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    b = in(vreg) stage0_vreg::to_v16(b),
                    out = lateout(vreg) out,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = stage0_vreg::from_v16(out);
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let mut out = [0u8; 16];
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "ldr {q1:q}, [{b}]",
                    "cmhi {q0:v}.16b, {q0:v}.16b, {q1:v}.16b",
                    "str {q0:q}, [{out}]",
                    a = in(reg) a.0.as_ptr(),
                    b = in(reg) b.0.as_ptr(),
                    out = in(reg) out.as_mut_ptr(),
                    q0 = out(vreg) _,
                    q1 = out(vreg) _,
                    options(nostack, preserves_flags),
                );
            }
            result = uint8x16_t(out);
        }
        result
    }
    #[inline(always)]
    pub fn vminvq_u8(a: uint8x16_t) -> u8 {
        let result: u8;
        #[cfg(eko_stage0_repr_simd)]
        {
            let res: u32;
            unsafe {
                crate::arch::asm!(
                    "uminv {tmp:b}, {a:v}.16b",
                    "umov {res:w}, {tmp:v}.b[0]",
                    a = in(vreg) stage0_vreg::to_v16(a),
                    tmp = out(vreg) _,
                    res = out(reg) res,
                    options(pure, nomem, nostack, preserves_flags),
                );
                result = res as u8;
            }
        }
        #[cfg(not(eko_stage0_repr_simd))]
        {
            let res: u32;
            unsafe {
                crate::arch::asm!(
                    "ldr {q0:q}, [{a}]",
                    "uminv {q0:b}, {q0:v}.16b",
                    "umov {res:w}, {q0:v}.b[0]",
                    a = in(reg) a.0.as_ptr(),
                    q0 = out(vreg) _,
                    res = out(reg) res,
                    options(nostack, preserves_flags),
                );
            }
            result = res as u8;
        }
        result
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
        uint64x2_t([(a.0[0] as u64) + (a.0[1] as u64), (a.0[2] as u64) + (a.0[3] as u64)])
    }

    // Unsigned widening, pairwise and byte operations used by zlib-rs.

    #[inline]
    pub fn vaddw_u8(a: uint16x8_t, b: uint8x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| a.0[i].wrapping_add(b.0[i] as u16))
    }
    #[inline]
    pub fn vaddw_high_u8(a: uint16x8_t, b: uint8x16_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| a.0[i].wrapping_add(b.0[i + 8] as u16))
    }
    #[inline]
    pub fn vdupq_n_u16(value: u16) -> uint16x8_t {
        uint16x8_t([value; 8])
    }
    #[inline]
    pub fn vget_high_u32(a: uint32x4_t) -> uint32x2_t {
        uint32x2_t([a.0[2], a.0[3]])
    }
    #[inline]
    #[rustc_legacy_const_generics(1)]
    pub fn vget_lane_u32<const N: i32>(v: uint32x2_t) -> u32 {
        const {
            assert!(N >= 0 && N < 2);
        }
        v.0[N as usize]
    }
    #[inline]
    pub fn vget_low_u8(a: uint8x16_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| a.0[i])
    }
    #[inline]
    pub fn vget_low_u16(a: uint16x8_t) -> uint16x4_t {
        lanes!(4, uint16x4_t, |i| a.0[i])
    }
    #[inline]
    pub fn vget_low_u32(a: uint32x4_t) -> uint32x2_t {
        uint32x2_t([a.0[0], a.0[1]])
    }

    /// Reads 64 consecutive bytes into four vectors, without an alignment requirement.
    #[inline]
    pub unsafe fn vld1q_u8_x4(a: *const u8) -> uint8x16x4_t {
        unsafe {
            uint8x16x4_t(vld1q_u8(a), vld1q_u8(a.add(16)), vld1q_u8(a.add(32)), vld1q_u8(a.add(48)))
        }
    }
    /// Reads 64 bytes and deinterleaves them into four vectors.
    #[inline]
    pub unsafe fn vld4q_u8(a: *const u8) -> uint8x16x4_t {
        unsafe {
            let bytes = crate::ptr::read_unaligned(a as *const [u8; 64]);
            uint8x16x4_t(
                lanes!(16, uint8x16_t, |i| bytes[4 * i]),
                lanes!(16, uint8x16_t, |i| bytes[4 * i + 1]),
                lanes!(16, uint8x16_t, |i| bytes[4 * i + 2]),
                lanes!(16, uint8x16_t, |i| bytes[4 * i + 3]),
            )
        }
    }
    #[inline]
    pub fn vmlal_u16(a: uint32x4_t, b: uint16x4_t, c: uint16x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| a.0[i].wrapping_add((b.0[i] as u32) * (c.0[i] as u32)))
    }
    #[inline]
    pub fn vmlal_high_u16(a: uint32x4_t, b: uint16x8_t, c: uint16x8_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| a.0[i].wrapping_add((b.0[i + 4] as u32) * (c.0[i + 4] as u32)))
    }
    #[inline]
    pub fn vpadalq_u8(a: uint16x8_t, b: uint8x16_t) -> uint16x8_t {
        let sums = vpaddlq_u8(b);
        lanes!(8, uint16x8_t, |i| a.0[i].wrapping_add(sums.0[i]))
    }
    #[inline]
    pub fn vpadalq_u16(a: uint32x4_t, b: uint16x8_t) -> uint32x4_t {
        let sums = vpaddlq_u16(b);
        lanes!(4, uint32x4_t, |i| a.0[i].wrapping_add(sums.0[i]))
    }
    #[inline]
    pub fn vpadd_u32(a: uint32x2_t, b: uint32x2_t) -> uint32x2_t {
        uint32x2_t([a.0[0].wrapping_add(a.0[1]), b.0[0].wrapping_add(b.0[1])])
    }
    #[inline]
    pub fn vrev16q_u8(a: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| a.0[i ^ 1])
    }
    #[inline]
    #[rustc_legacy_const_generics(2)]
    pub fn vsetq_lane_u32<const N: i32>(a: u32, mut b: uint32x4_t) -> uint32x4_t {
        const {
            assert!(N >= 0 && N < 4);
        }
        b.0[N as usize] = a;
        b
    }
    #[inline]
    #[rustc_legacy_const_generics(1)]
    pub fn vshlq_n_u32<const N: i32>(a: uint32x4_t) -> uint32x4_t {
        const {
            assert!(N >= 0 && N < 32);
        }
        lanes!(4, uint32x4_t, |i| a.0[i] << (N as u32))
    }
    /// Keeps the top N bits of each lane of a and inserts b shifted right by N.
    #[inline]
    #[rustc_legacy_const_generics(2)]
    pub fn vsriq_n_u8<const N: i32>(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        const {
            assert!(N >= 1 && N <= 8);
        }
        let mask = (0xffu16 >> (N as u32)) as u8;
        lanes!(16, uint8x16_t, |i| (a.0[i] & !mask) | ((b.0[i] as u16 >> (N as u32)) as u8))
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

    // Additional NEON operations used by fearless_simd.

    macro_rules! lanes_f64 {
        ($n:expr, $out:ident, |$i:ident| $body:expr) => {{
            let mut out = [0.0f64; $n];
            let mut $i = 0;
            while $i < $n {
                out[$i] = $body;
                $i += 1;
            }
            $out(out)
        }};
    }

    // Normalize the significand, then compute and round its integer square root.
    fn sqrt_f64(x: f64) -> f64 {
        if x == 0.0 || x == f64::INFINITY {
            return x;
        }
        if x < 0.0 || x.is_nan() {
            return f64::NAN;
        }
        let bits = x.to_bits();
        let mut exponent = ((bits >> 52) as i32) - 1023;
        let mut significand = bits & ((1u64 << 52) - 1);
        if exponent == -1023 {
            exponent = -1022;
            while significand < (1u64 << 52) {
                significand <<= 1;
                exponent -= 1;
            }
        } else {
            significand |= 1u64 << 52;
        }
        if exponent % 2 != 0 {
            significand <<= 1;
            exponent -= 1;
        }
        let radicand = (significand as u128) << 52;
        let mut lo = 1u128 << 52;
        let mut hi = 1u128 << 53;
        while hi - lo > 1 {
            let mid = (lo + hi) >> 1;
            if mid * mid <= radicand {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        if radicand - lo * lo > lo {
            lo += 1;
        }
        let result = (((exponent / 2 + 1023) as u64) << 52) + (lo as u64 - (1u64 << 52));
        f64::from_bits(result)
    }

    // Modes: truncation, floor, ceiling, nearest with ties to even.
    fn round_f64(x: f64, mode: u8) -> f64 {
        let abs = x.abs();
        if !x.is_finite() || abs >= 4503599627370496.0 || abs == 0.0 {
            return x;
        }
        let integer = abs as u64;
        let fraction = abs - integer as f64;
        let increment = if mode == 1 {
            x < 0.0 && fraction != 0.0
        } else if mode == 2 {
            x > 0.0 && fraction != 0.0
        } else {
            mode == 3 && (fraction > 0.5 || (fraction == 0.5 && integer & 1 != 0))
        };
        ((integer + increment as u64) as f64).copysign(x)
    }

    fn float_min(a: f64, b: f64, number: bool) -> f64 {
        if a.is_nan() {
            if number {
                b
            } else {
                a
            }
        } else if b.is_nan() {
            if number {
                a
            } else {
                b
            }
        } else if a < b || (a == b && a.is_sign_negative()) {
            a
        } else {
            b
        }
    }

    fn float_max(a: f64, b: f64, number: bool) -> f64 {
        if a.is_nan() {
            if number {
                b
            } else {
                a
            }
        } else if b.is_nan() {
            if number {
                a
            } else {
                b
            }
        } else if a > b || (a == b && a.is_sign_positive()) {
            a
        } else {
            b
        }
    }

    pub fn vabsq_f64(a: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| a.0[i].abs())
    }

    pub fn vaddq_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| a.0[i].wrapping_add(b.0[i]))
    }

    pub fn vaddq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| a.0[i].wrapping_add(b.0[i]))
    }

    pub fn vaddq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| a.0[i].wrapping_add(b.0[i]))
    }

    pub fn vaddv_u8(a: uint8x8_t) -> u8 {
        let mut out = a.0[0];
        let mut i = 1;
        while i < 8 {
            out = out.wrapping_add(a.0[i]);
            i += 1;
        }
        out
    }

    pub fn vaddvq_u16(a: uint16x8_t) -> u16 {
        let mut out = a.0[0];
        let mut i = 1;
        while i < 8 {
            out = out.wrapping_add(a.0[i]);
            i += 1;
        }
        out
    }

    pub fn vaddvq_u64(a: uint64x2_t) -> u64 {
        let mut out = a.0[0];
        let mut i = 1;
        while i < 2 {
            out = out.wrapping_add(a.0[i]);
            i += 1;
        }
        out
    }

    pub fn vandq_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i] & b.0[i])
    }

    pub fn vandq_s64(a: int64x2_t, b: int64x2_t) -> int64x2_t {
        lanes!(2, int64x2_t, |i| a.0[i] & b.0[i])
    }

    pub fn vandq_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| a.0[i] & b.0[i])
    }

    pub fn vandq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| a.0[i] & b.0[i])
    }

    pub fn vandq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| a.0[i] & b.0[i])
    }

    pub fn vandq_u64(a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| a.0[i] & b.0[i])
    }

    pub fn vbslq_f32(a: uint32x4_t, b: float32x4_t, c: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| f32::from_bits(
            (a.0[i] & b.0[i].to_bits()) | (!a.0[i] & c.0[i].to_bits())
        ))
    }

    pub fn vbslq_f64(a: uint64x2_t, b: float64x2_t, c: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| f64::from_bits(
            (a.0[i] & b.0[i].to_bits()) | (!a.0[i] & c.0[i].to_bits())
        ))
    }

    pub fn vbslq_s16(a: uint16x8_t, b: int16x8_t, c: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| ((a.0[i] & b.0[i] as u16) | (!a.0[i] & c.0[i] as u16)) as i16)
    }

    pub fn vbslq_s32(a: uint32x4_t, b: int32x4_t, c: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| ((a.0[i] & b.0[i] as u32) | (!a.0[i] & c.0[i] as u32)) as i32)
    }

    pub fn vbslq_s64(a: uint64x2_t, b: int64x2_t, c: int64x2_t) -> int64x2_t {
        lanes!(2, int64x2_t, |i| ((a.0[i] & b.0[i] as u64) | (!a.0[i] & c.0[i] as u64)) as i64)
    }

    pub fn vbslq_s8(a: uint8x16_t, b: int8x16_t, c: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| ((a.0[i] & b.0[i] as u8) | (!a.0[i] & c.0[i] as u8)) as i8)
    }

    pub fn vbslq_u16(a: uint16x8_t, b: uint16x8_t, c: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| ((a.0[i] & b.0[i] as u16) | (!a.0[i] & c.0[i] as u16)) as u16)
    }

    pub fn vbslq_u32(a: uint32x4_t, b: uint32x4_t, c: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| ((a.0[i] & b.0[i] as u32) | (!a.0[i] & c.0[i] as u32)) as u32)
    }

    pub fn vceqq_f32(a: float32x4_t, b: float32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] == b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vceqq_f64(a: float64x2_t, b: float64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| if a.0[i] == b.0[i] { u64::MAX } else { 0 })
    }

    pub fn vceqq_s16(a: int16x8_t, b: int16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] == b.0[i] { u16::MAX } else { 0 })
    }

    pub fn vceqq_s32(a: int32x4_t, b: int32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] == b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vceqq_s64(a: int64x2_t, b: int64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| if a.0[i] == b.0[i] { u64::MAX } else { 0 })
    }

    pub fn vceqq_s8(a: int8x16_t, b: int8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] == b.0[i] { u8::MAX } else { 0 })
    }

    pub fn vceqq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] == b.0[i] { u16::MAX } else { 0 })
    }

    pub fn vceqq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] == b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcgeq_f32(a: float32x4_t, b: float32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] >= b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcgeq_f64(a: float64x2_t, b: float64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| if a.0[i] >= b.0[i] { u64::MAX } else { 0 })
    }

    pub fn vcgeq_s16(a: int16x8_t, b: int16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] >= b.0[i] { u16::MAX } else { 0 })
    }

    pub fn vcgeq_s32(a: int32x4_t, b: int32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] >= b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcgeq_s8(a: int8x16_t, b: int8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] >= b.0[i] { u8::MAX } else { 0 })
    }

    pub fn vcgeq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] >= b.0[i] { u16::MAX } else { 0 })
    }

    pub fn vcgeq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] >= b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcgeq_u64(a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| if a.0[i] >= b.0[i] { u64::MAX } else { 0 })
    }

    pub fn vcgtq_f32(a: float32x4_t, b: float32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] > b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcgtq_f64(a: float64x2_t, b: float64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| if a.0[i] > b.0[i] { u64::MAX } else { 0 })
    }

    pub fn vcgtq_s16(a: int16x8_t, b: int16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] > b.0[i] { u16::MAX } else { 0 })
    }

    pub fn vcgtq_s32(a: int32x4_t, b: int32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] > b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcgtq_s8(a: int8x16_t, b: int8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] > b.0[i] { u8::MAX } else { 0 })
    }

    pub fn vcgtq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] > b.0[i] { u16::MAX } else { 0 })
    }

    pub fn vcgtq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] > b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcleq_f32(a: float32x4_t, b: float32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] <= b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcleq_f64(a: float64x2_t, b: float64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| if a.0[i] <= b.0[i] { u64::MAX } else { 0 })
    }

    pub fn vcleq_s16(a: int16x8_t, b: int16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] <= b.0[i] { u16::MAX } else { 0 })
    }

    pub fn vcleq_s32(a: int32x4_t, b: int32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] <= b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcleq_s8(a: int8x16_t, b: int8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] <= b.0[i] { u8::MAX } else { 0 })
    }

    pub fn vcleq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] <= b.0[i] { u16::MAX } else { 0 })
    }

    pub fn vcleq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] <= b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcltq_f32(a: float32x4_t, b: float32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] < b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcltq_f64(a: float64x2_t, b: float64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| if a.0[i] < b.0[i] { u64::MAX } else { 0 })
    }

    pub fn vcltq_s16(a: int16x8_t, b: int16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] < b.0[i] { u16::MAX } else { 0 })
    }

    pub fn vcltq_s32(a: int32x4_t, b: int32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] < b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcltq_s64(a: int64x2_t, b: int64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| if a.0[i] < b.0[i] { u64::MAX } else { 0 })
    }

    pub fn vcltq_s8(a: int8x16_t, b: int8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] < b.0[i] { u8::MAX } else { 0 })
    }

    pub fn vcltq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] < b.0[i] { u16::MAX } else { 0 })
    }

    pub fn vcltq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] < b.0[i] { u32::MAX } else { 0 })
    }

    pub fn vcltq_u64(a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| if a.0[i] < b.0[i] { u64::MAX } else { 0 })
    }

    pub fn vcombine_s8(a: int8x8_t, b: int8x8_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| if i < 8 { a.0[i] } else { b.0[i - 8] })
    }

    pub fn vcvtq_f32_u32(a: uint32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| a.0[i] as f32)
    }

    pub fn vcvtq_f64_s64(a: int64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| a.0[i] as f64)
    }

    pub fn vcvtq_s64_f64(a: float64x2_t) -> int64x2_t {
        lanes!(2, int64x2_t, |i| a.0[i] as i64)
    }

    pub fn vcvtq_u32_f32(a: float32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| a.0[i] as u32)
    }

    pub fn vdivq_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| a.0[i] / b.0[i])
    }

    pub fn vdivq_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| a.0[i] / b.0[i])
    }

    pub fn vdupq_n_s64(value: i64) -> int64x2_t {
        int64x2_t([value; 2])
    }

    pub fn vdupq_n_s8(value: i8) -> int8x16_t {
        int8x16_t([value; 16])
    }

    pub fn vdupq_n_u64(value: u64) -> uint64x2_t {
        uint64x2_t([value; 2])
    }

    pub fn veorq_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i] ^ b.0[i])
    }

    pub fn veorq_s64(a: int64x2_t, b: int64x2_t) -> int64x2_t {
        lanes!(2, int64x2_t, |i| a.0[i] ^ b.0[i])
    }

    pub fn veorq_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| a.0[i] ^ b.0[i])
    }

    pub fn veorq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| a.0[i] ^ b.0[i])
    }

    pub fn veorq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| a.0[i] ^ b.0[i])
    }

    pub fn veorq_u64(a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| a.0[i] ^ b.0[i])
    }

    pub fn vfmsq_f64(a: float64x2_t, b: float64x2_t, c: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| a.0[i] - b.0[i] * c.0[i])
    }

    pub fn vget_high_u8(a: uint8x16_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| a.0[i + 8])
    }

    pub unsafe fn vld4q_f32(a: *const f32) -> float32x4x4_t {
        let values = unsafe { crate::ptr::read_unaligned(a as *const [f32; 16]) };
        float32x4x4_t(
            lanes_f32!(4, float32x4_t, |i| values[4 * i + 0]),
            lanes_f32!(4, float32x4_t, |i| values[4 * i + 1]),
            lanes_f32!(4, float32x4_t, |i| values[4 * i + 2]),
            lanes_f32!(4, float32x4_t, |i| values[4 * i + 3]),
        )
    }

    pub unsafe fn vld4q_u16(a: *const u16) -> uint16x8x4_t {
        let values = unsafe { crate::ptr::read_unaligned(a as *const [u16; 32]) };
        uint16x8x4_t(
            lanes!(8, uint16x8_t, |i| values[4 * i + 0]),
            lanes!(8, uint16x8_t, |i| values[4 * i + 1]),
            lanes!(8, uint16x8_t, |i| values[4 * i + 2]),
            lanes!(8, uint16x8_t, |i| values[4 * i + 3]),
        )
    }

    pub unsafe fn vld4q_u32(a: *const u32) -> uint32x4x4_t {
        let values = unsafe { crate::ptr::read_unaligned(a as *const [u32; 16]) };
        uint32x4x4_t(
            lanes!(4, uint32x4_t, |i| values[4 * i + 0]),
            lanes!(4, uint32x4_t, |i| values[4 * i + 1]),
            lanes!(4, uint32x4_t, |i| values[4 * i + 2]),
            lanes!(4, uint32x4_t, |i| values[4 * i + 3]),
        )
    }

    pub fn vmaxnmq_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| float_max(a.0[i] as f64, b.0[i] as f64, true) as f32)
    }

    pub fn vmaxnmq_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| float_max(a.0[i] as f64, b.0[i] as f64, true) as f64)
    }

    pub fn vmaxq_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| float_max(a.0[i] as f64, b.0[i] as f64, false) as f64)
    }

    pub fn vmaxq_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| if a.0[i] > b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vmaxq_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| if a.0[i] > b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vmaxq_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| if a.0[i] > b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vmaxq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] > b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vmaxq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] > b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vmaxq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] > b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vmaxvq_u32(a: uint32x4_t) -> u32 {
        let mut out = a.0[0];
        let mut i = 1;
        while i < 4 {
            if a.0[i] > out {
                out = a.0[i];
            }
            i += 1;
        }
        out
    }

    pub fn vminnmq_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| float_min(a.0[i] as f64, b.0[i] as f64, true) as f32)
    }

    pub fn vminnmq_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| float_min(a.0[i] as f64, b.0[i] as f64, true) as f64)
    }

    pub fn vminq_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| float_min(a.0[i] as f64, b.0[i] as f64, false) as f64)
    }

    pub fn vminq_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| if a.0[i] < b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vminq_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| if a.0[i] < b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vminq_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| if a.0[i] < b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vminq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if a.0[i] < b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vminq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if a.0[i] < b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vminq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if a.0[i] < b.0[i] { a.0[i] } else { b.0[i] })
    }

    pub fn vminvq_u32(a: uint32x4_t) -> u32 {
        let mut out = a.0[0];
        let mut i = 1;
        while i < 4 {
            if a.0[i] < out {
                out = a.0[i];
            }
            i += 1;
        }
        out
    }

    pub fn vmovl_u8(a: uint8x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| a.0[i] as u16)
    }

    pub fn vmovn_s16(a: int16x8_t) -> int8x8_t {
        lanes!(8, int8x8_t, |i| a.0[i] as i8)
    }

    pub fn vmovn_u16(a: uint16x8_t) -> uint8x8_t {
        lanes!(8, uint8x8_t, |i| a.0[i] as u8)
    }

    pub fn vmulq_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i].wrapping_mul(b.0[i]))
    }

    pub fn vmulq_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| a.0[i].wrapping_mul(b.0[i]))
    }

    pub fn vmulq_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| a.0[i].wrapping_mul(b.0[i]))
    }

    pub fn vmulq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| a.0[i].wrapping_mul(b.0[i]))
    }

    pub fn vmulq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| a.0[i].wrapping_mul(b.0[i]))
    }

    pub fn vmulq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| a.0[i].wrapping_mul(b.0[i]))
    }

    pub fn vmvnq_s16(a: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| !a.0[i])
    }

    pub fn vmvnq_s32(a: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| !a.0[i])
    }

    pub fn vmvnq_s8(a: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| !a.0[i])
    }

    pub fn vmvnq_u16(a: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| !a.0[i])
    }

    pub fn vmvnq_u32(a: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| !a.0[i])
    }

    pub fn vnegq_f64(a: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| -a.0[i])
    }

    pub fn vnegq_s16(a: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i].wrapping_neg())
    }

    pub fn vnegq_s8(a: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| a.0[i].wrapping_neg())
    }

    pub fn vorrq_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i] | b.0[i])
    }

    pub fn vorrq_s64(a: int64x2_t, b: int64x2_t) -> int64x2_t {
        lanes!(2, int64x2_t, |i| a.0[i] | b.0[i])
    }

    pub fn vorrq_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| a.0[i] | b.0[i])
    }

    pub fn vorrq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| a.0[i] | b.0[i])
    }

    pub fn vorrq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| a.0[i] | b.0[i])
    }

    pub fn vorrq_u64(a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| a.0[i] | b.0[i])
    }

    pub fn vrecpeq_f32(a: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| 1.0 / a.0[i])
    }

    pub fn vrecpeq_f64(a: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| 1.0 / a.0[i])
    }

    pub fn vreinterpretq_f32_f64(a: float64x2_t) -> float32x4_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_f32_u32(a: uint32x4_t) -> float32x4_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_f64_f32(a: float32x4_t) -> float64x2_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_f64_u64(a: uint64x2_t) -> float64x2_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_s32_f32(a: float32x4_t) -> int32x4_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_s32_s64(a: int64x2_t) -> int32x4_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_s64_s32(a: int32x4_t) -> int64x2_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_s64_u64(a: uint64x2_t) -> int64x2_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_s8_u8(a: uint8x16_t) -> int8x16_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u16_s16(a: int16x8_t) -> uint16x8_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u32_f32(a: float32x4_t) -> uint32x4_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u32_s16(a: int16x8_t) -> uint32x4_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u32_s64(a: int64x2_t) -> uint32x4_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u32_s8(a: int8x16_t) -> uint32x4_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u32_u16(a: uint16x8_t) -> uint32x4_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u32_u64(a: uint64x2_t) -> uint32x4_t {
        unsafe { crate::mem::transmute(a) }
    }

    #[inline]
    #[target_feature(enable = "neon")]
    pub fn vreinterpretq_u32_u8(a: uint8x16_t) -> uint32x4_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u64_f64(a: float64x2_t) -> uint64x2_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u64_s64(a: int64x2_t) -> uint64x2_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u8_f32(a: float32x4_t) -> uint8x16_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u8_s16(a: int16x8_t) -> uint8x16_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u8_s32(a: int32x4_t) -> uint8x16_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u8_s8(a: int8x16_t) -> uint8x16_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vreinterpretq_u8_u16(a: uint16x8_t) -> uint8x16_t {
        unsafe { crate::mem::transmute(a) }
    }

    #[inline]
    #[target_feature(enable = "neon")]
    pub fn vreinterpretq_u8_u32(a: uint32x4_t) -> uint8x16_t {
        unsafe { crate::mem::transmute(a) }
    }

    pub fn vrndmq_f32(a: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| round_f64(a.0[i] as f64, 1) as f32)
    }

    pub fn vrndmq_f64(a: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| round_f64(a.0[i] as f64, 1) as f64)
    }

    pub fn vrndnq_f32(a: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| round_f64(a.0[i] as f64, 3) as f32)
    }

    pub fn vrndnq_f64(a: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| round_f64(a.0[i] as f64, 3) as f64)
    }

    pub fn vrndpq_f32(a: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| round_f64(a.0[i] as f64, 2) as f32)
    }

    pub fn vrndpq_f64(a: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| round_f64(a.0[i] as f64, 2) as f64)
    }

    pub fn vrndq_f32(a: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| round_f64(a.0[i] as f64, 0) as f32)
    }

    pub fn vrndq_f64(a: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| round_f64(a.0[i] as f64, 0) as f64)
    }

    pub fn vshlq_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| {
            let shift = b.0[i] as i64;
            if shift >= 16 || shift <= -16 {
                0
            } else if shift >= 0 {
                a.0[i] << (shift as u32)
            } else {
                a.0[i] >> (-shift as u32)
            }
        })
    }

    pub fn vshlq_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| {
            let shift = b.0[i] as i64;
            if shift >= 32 || shift <= -32 {
                0
            } else if shift >= 0 {
                a.0[i] << (shift as u32)
            } else {
                a.0[i] >> (-shift as u32)
            }
        })
    }

    pub fn vshlq_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| {
            let shift = b.0[i] as i64;
            if shift >= 8 || shift <= -8 {
                0
            } else if shift >= 0 {
                a.0[i] << (shift as u32)
            } else {
                a.0[i] >> (-shift as u32)
            }
        })
    }

    pub fn vshlq_u16(a: uint16x8_t, b: int16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| {
            let shift = b.0[i] as i64;
            if shift >= 16 || shift <= -16 {
                0
            } else if shift >= 0 {
                a.0[i] << (shift as u32)
            } else {
                a.0[i] >> (-shift as u32)
            }
        })
    }

    pub fn vshlq_u64(a: uint64x2_t, b: int64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| {
            let shift = b.0[i] as i64;
            if shift >= 64 || shift <= -64 {
                0
            } else if shift >= 0 {
                a.0[i] << (shift as u32)
            } else {
                a.0[i] >> (-shift as u32)
            }
        })
    }

    pub fn vshlq_u8(a: uint8x16_t, b: int8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| {
            let shift = b.0[i] as i64;
            if shift >= 8 || shift <= -8 {
                0
            } else if shift >= 0 {
                a.0[i] << (shift as u32)
            } else {
                a.0[i] >> (-shift as u32)
            }
        })
    }

    pub fn vsqrtq_f32(a: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| sqrt_f64(a.0[i] as f64) as f32)
    }

    pub fn vsqrtq_f64(a: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| sqrt_f64(a.0[i] as f64) as f64)
    }

    pub unsafe fn vst4q_f32(a: *mut f32, b: float32x4x4_t) {
        let mut i = 0;
        while i < 4 {
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 0), b.0 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 1), b.1 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 2), b.2 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 3), b.3 .0[i]);
            }
            i += 1;
        }
    }

    pub unsafe fn vst4q_u16(a: *mut u16, b: uint16x8x4_t) {
        let mut i = 0;
        while i < 8 {
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 0), b.0 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 1), b.1 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 2), b.2 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 3), b.3 .0[i]);
            }
            i += 1;
        }
    }

    pub unsafe fn vst4q_u32(a: *mut u32, b: uint32x4x4_t) {
        let mut i = 0;
        while i < 4 {
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 0), b.0 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 1), b.1 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 2), b.2 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 3), b.3 .0[i]);
            }
            i += 1;
        }
    }

    pub unsafe fn vst4q_u8(a: *mut u8, b: uint8x16x4_t) {
        let mut i = 0;
        while i < 16 {
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 0), b.0 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 1), b.1 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 2), b.2 .0[i]);
            }
            unsafe {
                crate::ptr::write_unaligned(a.add(4 * i + 3), b.3 .0[i]);
            }
            i += 1;
        }
    }

    pub fn vsubq_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| a.0[i].wrapping_sub(b.0[i]))
    }

    pub fn vsubq_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| a.0[i].wrapping_sub(b.0[i]))
    }

    pub fn vsubq_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| a.0[i].wrapping_sub(b.0[i]))
    }

    pub fn vsubq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| a.0[i].wrapping_sub(b.0[i]))
    }

    pub fn vsubq_u64(a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
        lanes!(2, uint64x2_t, |i| a.0[i].wrapping_sub(b.0[i]))
    }

    pub fn vuzp1q_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| if i < 2 { a.0[2 * i + 0] } else { b.0[2 * (i - 2) + 0] })
    }

    pub fn vuzp1q_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| if i < 1 { a.0[2 * i + 0] } else { b.0[2 * (i - 1) + 0] })
    }

    pub fn vuzp1q_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| if i < 4 { a.0[2 * i + 0] } else { b.0[2 * (i - 4) + 0] })
    }

    pub fn vuzp1q_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| if i < 2 { a.0[2 * i + 0] } else { b.0[2 * (i - 2) + 0] })
    }

    pub fn vuzp1q_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| if i < 8 { a.0[2 * i + 0] } else { b.0[2 * (i - 8) + 0] })
    }

    pub fn vuzp1q_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if i < 4 { a.0[2 * i + 0] } else { b.0[2 * (i - 4) + 0] })
    }

    pub fn vuzp1q_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if i < 2 { a.0[2 * i + 0] } else { b.0[2 * (i - 2) + 0] })
    }

    pub fn vuzp1q_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if i < 8 { a.0[2 * i + 0] } else { b.0[2 * (i - 8) + 0] })
    }

    pub fn vuzp2q_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| if i < 2 { a.0[2 * i + 1] } else { b.0[2 * (i - 2) + 1] })
    }

    pub fn vuzp2q_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| if i < 1 { a.0[2 * i + 1] } else { b.0[2 * (i - 1) + 1] })
    }

    pub fn vuzp2q_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| if i < 4 { a.0[2 * i + 1] } else { b.0[2 * (i - 4) + 1] })
    }

    pub fn vuzp2q_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| if i < 2 { a.0[2 * i + 1] } else { b.0[2 * (i - 2) + 1] })
    }

    pub fn vuzp2q_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| if i < 8 { a.0[2 * i + 1] } else { b.0[2 * (i - 8) + 1] })
    }

    pub fn vuzp2q_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if i < 4 { a.0[2 * i + 1] } else { b.0[2 * (i - 4) + 1] })
    }

    pub fn vuzp2q_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if i < 2 { a.0[2 * i + 1] } else { b.0[2 * (i - 2) + 1] })
    }

    pub fn vuzp2q_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if i < 8 { a.0[2 * i + 1] } else { b.0[2 * (i - 8) + 1] })
    }

    pub fn vzip1q_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| if i % 2 == 0 { a.0[i / 2 + 0] } else { b.0[i / 2 + 0] })
    }

    pub fn vzip1q_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| if i % 2 == 0 { a.0[i / 2 + 0] } else { b.0[i / 2 + 0] })
    }

    pub fn vzip1q_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| if i % 2 == 0 { a.0[i / 2 + 0] } else { b.0[i / 2 + 0] })
    }

    pub fn vzip1q_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| if i % 2 == 0 { a.0[i / 2 + 0] } else { b.0[i / 2 + 0] })
    }

    pub fn vzip1q_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| if i % 2 == 0 { a.0[i / 2 + 0] } else { b.0[i / 2 + 0] })
    }

    pub fn vzip1q_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if i % 2 == 0 { a.0[i / 2 + 0] } else { b.0[i / 2 + 0] })
    }

    pub fn vzip1q_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if i % 2 == 0 { a.0[i / 2 + 0] } else { b.0[i / 2 + 0] })
    }

    pub fn vzip1q_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if i % 2 == 0 { a.0[i / 2 + 0] } else { b.0[i / 2 + 0] })
    }

    pub fn vzip2q_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        lanes_f32!(4, float32x4_t, |i| if i % 2 == 0 { a.0[i / 2 + 2] } else { b.0[i / 2 + 2] })
    }

    pub fn vzip2q_f64(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        lanes_f64!(2, float64x2_t, |i| if i % 2 == 0 { a.0[i / 2 + 1] } else { b.0[i / 2 + 1] })
    }

    pub fn vzip2q_s16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
        lanes!(8, int16x8_t, |i| if i % 2 == 0 { a.0[i / 2 + 4] } else { b.0[i / 2 + 4] })
    }

    pub fn vzip2q_s32(a: int32x4_t, b: int32x4_t) -> int32x4_t {
        lanes!(4, int32x4_t, |i| if i % 2 == 0 { a.0[i / 2 + 2] } else { b.0[i / 2 + 2] })
    }

    pub fn vzip2q_s8(a: int8x16_t, b: int8x16_t) -> int8x16_t {
        lanes!(16, int8x16_t, |i| if i % 2 == 0 { a.0[i / 2 + 8] } else { b.0[i / 2 + 8] })
    }

    pub fn vzip2q_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
        lanes!(8, uint16x8_t, |i| if i % 2 == 0 { a.0[i / 2 + 4] } else { b.0[i / 2 + 4] })
    }

    pub fn vzip2q_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        lanes!(4, uint32x4_t, |i| if i % 2 == 0 { a.0[i / 2 + 2] } else { b.0[i / 2 + 2] })
    }

    pub fn vzip2q_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        lanes!(16, uint8x16_t, |i| if i % 2 == 0 { a.0[i / 2 + 8] } else { b.0[i / 2 + 8] })
    }
}
