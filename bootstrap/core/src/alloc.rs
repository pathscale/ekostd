use crate::mem::{align_of, size_of};

pub struct Layout {
    size: usize,
    align: usize,
}

impl crate::marker::Copy for Layout {}
impl crate::clone::Clone for Layout {
    fn clone(&self) -> Self {
        *self
    }
}

pub struct LayoutError;
pub type LayoutErr = LayoutError;
impl crate::marker::Copy for LayoutError {}
impl crate::clone::Clone for LayoutError {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::cmp::PartialEq for LayoutError {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
impl crate::cmp::Eq for LayoutError {}
impl crate::fmt::Debug for LayoutError {
    fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
        f.write_str("LayoutError")
    }
}
impl crate::fmt::Display for LayoutError {
    fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
        f.write_str("invalid parameters to Layout::from_size_align")
    }
}

impl crate::error::Error for LayoutError {}

impl Layout {
    pub const fn from_size_align(size: usize, align: usize) -> Result<Self, LayoutError> {
        if align == 0
            || (align & (align - 1)) != 0
            || size > (0x7fff_ffff_ffff_ffff_usize - (align - 1))
        {
            Err(LayoutError)
        } else {
            Ok(Self { size, align })
        }
    }

    pub const unsafe fn from_size_align_unchecked(size: usize, align: usize) -> Self {
        Self { size, align }
    }

    /// As `from_size_align_unchecked`, with the alignment already known to be a power of two.
    pub const unsafe fn from_size_alignment_unchecked(
        size: usize,
        alignment: crate::mem::Alignment,
    ) -> Self {
        Self { size, align: alignment.as_usize() }
    }

    pub const fn size(&self) -> usize {
        self.size
    }
    pub const fn align(&self) -> usize {
        self.align
    }

    pub const fn new<T>() -> Self {
        // SAFETY: Type layouts satisfy the compiler's allocation layout constraints.
        unsafe { Self::from_size_align_unchecked(size_of::<T>(), align_of::<T>()) }
    }

    pub fn array<T>(n: usize) -> Result<Self, LayoutError> {
        let element_size = size_of::<T>();
        if element_size != 0 && n > (0x7fff_ffff_ffff_ffff_usize / element_size) {
            return Err(LayoutError);
        }
        Self::from_size_align(element_size * n, align_of::<T>())
    }

    pub fn for_value<T: ?Sized>(t: &T) -> Self {
        unsafe { Self::for_value_raw(t as *const T) }
    }

    pub unsafe fn for_value_raw<T: ?Sized>(t: *const T) -> Self {
        let size = unsafe { crate::mem::size_of_val_raw(t) };
        let align = unsafe { crate::mem::align_of_val_raw(t) };
        unsafe { Self::from_size_align_unchecked(size, align) }
    }

    pub const fn padding_needed_for(&self, align: usize) -> usize {
        if align == 0 {
            return 0;
        }
        let remainder = self.size & (align - 1);
        if remainder == 0 {
            0
        } else {
            align - remainder
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct AllocError;
impl crate::fmt::Display for AllocError {
    fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
        f.write_str("memory allocation failed")
    }
}
impl crate::error::Error for AllocError {}

#[cfg(unix)]
unsafe extern "C" {
    fn write(fd: i32, buf: *const u8, count: usize) -> isize;
}

#[cfg(target_os = "solana")]
unsafe extern "C" {
    fn sol_log_(message: *const u8, len: u64);
}

pub(crate) struct RawTrapBuf {
    buf: [u8; 192],
    len: usize,
}

impl RawTrapBuf {
    pub(crate) const fn new() -> Self {
        Self { buf: [0u8; 192], len: 0 }
    }

    pub(crate) const fn push_bytes(&mut self, bytes: &[u8]) {
        let mut i = 0;
        while i < bytes.len() && self.len < self.buf.len() {
            self.buf[self.len] = bytes[i];
            self.len += 1;
            i += 1;
        }
    }

    pub(crate) const fn push_usize(&mut self, mut value: usize) {
        let mut digits = [0u8; 20];
        let mut d = digits.len();
        loop {
            d -= 1;
            digits[d] = b'0' + (value % 10) as u8;
            value /= 10;
            if value == 0 {
                break;
            }
        }
        while d < digits.len() && self.len < self.buf.len() {
            self.buf[self.len] = digits[d];
            self.len += 1;
            d += 1;
        }
    }

    #[rustc_do_not_const_check]
    pub(crate) const fn write_stderr(&self) {
        #[cfg(unix)]
        unsafe {
            let _ = write(2, self.buf.as_ptr(), self.len);
        }
        #[cfg(target_os = "solana")]
        unsafe {
            sol_log_(self.buf.as_ptr(), self.len as u64);
        }
    }
}

#[cold]
#[inline(never)]
#[rustc_nounwind]
#[rustc_do_not_const_check]
pub(crate) const fn trap_abort_stderr(cause: &str) -> ! {
    let mut out = RawTrapBuf::new();
    out.push_bytes(b"trap: cause=");
    out.push_bytes(cause.as_bytes());
    out.push_bytes(b"\n");
    out.write_stderr();
    crate::intrinsics::abort()
}

#[cold]
#[inline(never)]
#[rustc_nounwind]
#[rustc_do_not_const_check]
pub(crate) const fn trap_abort_stderr_1(cause: &str, k1: &str, v1: usize) -> ! {
    let mut out = RawTrapBuf::new();
    out.push_bytes(b"trap: cause=");
    out.push_bytes(cause.as_bytes());
    out.push_bytes(b" ");
    out.push_bytes(k1.as_bytes());
    out.push_bytes(b"=");
    out.push_usize(v1);
    out.push_bytes(b"\n");
    out.write_stderr();
    crate::intrinsics::abort()
}

#[cold]
#[inline(never)]
#[rustc_nounwind]
#[rustc_do_not_const_check]
pub(crate) const fn trap_abort_stderr_2(
    cause: &str,
    k1: &str,
    v1: usize,
    k2: &str,
    v2: usize,
) -> ! {
    let mut out = RawTrapBuf::new();
    out.push_bytes(b"trap: cause=");
    out.push_bytes(cause.as_bytes());
    out.push_bytes(b" ");
    out.push_bytes(k1.as_bytes());
    out.push_bytes(b"=");
    out.push_usize(v1);
    out.push_bytes(b" ");
    out.push_bytes(k2.as_bytes());
    out.push_bytes(b"=");
    out.push_usize(v2);
    out.push_bytes(b"\n");
    out.write_stderr();
    crate::intrinsics::abort()
}

#[cold]
#[inline(never)]
#[rustc_nounwind]
#[rustc_do_not_const_check]
pub(crate) const fn trap_abort_stderr_3(
    cause: &str,
    k1: &str,
    v1: usize,
    k2: &str,
    v2: usize,
    k3: &str,
    v3: usize,
) -> ! {
    let mut out = RawTrapBuf::new();
    out.push_bytes(b"trap: cause=");
    out.push_bytes(cause.as_bytes());
    out.push_bytes(b" ");
    out.push_bytes(k1.as_bytes());
    out.push_bytes(b"=");
    out.push_usize(v1);
    out.push_bytes(b" ");
    out.push_bytes(k2.as_bytes());
    out.push_bytes(b"=");
    out.push_usize(v2);
    out.push_bytes(b" ");
    out.push_bytes(k3.as_bytes());
    out.push_bytes(b"=");
    out.push_usize(v3);
    out.push_bytes(b"\n");
    out.write_stderr();
    crate::intrinsics::abort()
}

#[cold]
#[inline(never)]
pub fn handle_alloc_error(layout: Layout) -> ! {
    trap_abort_stderr_2(
        "core::alloc::handle_alloc_error",
        "requested",
        layout.size(),
        "align",
        layout.align(),
    )
}

pub unsafe trait GlobalAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8;
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout);

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { self.alloc(layout) };
        if !ptr.is_null() {
            unsafe { crate::intrinsics::write_bytes(ptr, 0, layout.size()) };
        }
        ptr
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_layout = match Layout::from_size_align(new_size, layout.align()) {
            Ok(layout) => layout,
            Err(_) => return 0 as *mut u8,
        };
        let new_ptr = unsafe { self.alloc(new_layout) };
        if new_ptr.is_null() {
            return new_ptr;
        }
        let copy_size = if layout.size() < new_size { layout.size() } else { new_size };
        unsafe { crate::intrinsics::copy_nonoverlapping(ptr, new_ptr, copy_size) };
        unsafe { self.dealloc(ptr, layout) };
        new_ptr
    }
}

pub unsafe trait Allocator {
    fn allocate(&self, layout: Layout) -> Result<crate::ptr::NonNull<[u8]>, AllocError>;

    unsafe fn deallocate(&self, ptr: crate::ptr::NonNull<u8>, layout: Layout);
}

impl crate::cmp::PartialEq for Layout {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.align == other.align
    }
}
impl crate::cmp::Eq for Layout {}
