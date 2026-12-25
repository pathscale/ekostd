//! Compiler-recognized declarations matching the selected rustc's core source.
use crate::clone::Clone;
use crate::cmp::{Eq, PartialEq};
use crate::marker::{Copy, Sized};

#[repr(u32)]
pub enum AtomicOrdering { Relaxed = 0, Release = 1, Acquire = 2, AcqRel = 3, SeqCst = 4 }
impl Copy for AtomicOrdering {}
impl Clone for AtomicOrdering { fn clone(&self) -> Self { *self } }
impl PartialEq for AtomicOrdering {
    fn eq(&self, other: &Self) -> bool { (*self as u32) == (*other as u32) }
}
impl Eq for AtomicOrdering {}
impl crate::marker::StructuralPartialEq for AtomicOrdering {}
impl crate::marker::ConstParamTy_ for AtomicOrdering {}

#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_load<T: Copy, const ORD: AtomicOrdering>(src: *const T) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_store<T: Copy, const ORD: AtomicOrdering>(dst: *mut T, val: T);
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_xchg<T: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: T) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_cxchg<T: Copy, const SUCCESS: AtomicOrdering, const FAILURE: AtomicOrdering>(dst: *mut T, old: T, src: T) -> (T, bool);
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_cxchgweak<T: Copy, const SUCCESS: AtomicOrdering, const FAILURE: AtomicOrdering>(dst: *mut T, old: T, src: T) -> (T, bool);
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_xadd<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_xsub<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_and<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_or<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_xor<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_fence<const ORD: AtomicOrdering>();

pub mod simd {
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_add<T>(x: T, y: T) -> T;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_sub<T>(x: T, y: T) -> T;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_and<T>(x: T, y: T) -> T;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_or<T>(x: T, y: T) -> T;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_xor<T>(x: T, y: T) -> T;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_shl<T>(x: T, y: T) -> T;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_shr<T>(x: T, y: T) -> T;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_eq<T, U>(x: T, y: T) -> U;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_ne<T, U>(x: T, y: T) -> U;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_lt<T, U>(x: T, y: T) -> U;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_le<T, U>(x: T, y: T) -> U;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_gt<T, U>(x: T, y: T) -> U;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_ge<T, U>(x: T, y: T) -> U;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_reduce_max<T, U>(x: T) -> U;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_reduce_min<T, U>(x: T) -> U;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_extract<T, U>(x: T, idx: u32) -> U;
    #[rustc_intrinsic]
    #[rustc_nounwind]
    pub unsafe fn simd_cast<T, U>(x: T) -> U;
}
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_singlethreadfence<const ORD: AtomicOrdering>();
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn wrapping_add<T: Copy>(a: T, b: T) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn wrapping_sub<T: Copy>(a: T, b: T) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn wrapping_mul<T: Copy>(a: T, b: T) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn unchecked_add<T: Copy>(x: T, y: T) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn unchecked_sub<T: Copy>(x: T, y: T) -> T;
#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn unchecked_mul<T: Copy>(x: T, y: T) -> T;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn size_of<T>() -> usize;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn align_of<T>() -> usize;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn needs_drop<T: ?Sized>() -> bool;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn forget<T: ?Sized>(_: T);

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn transmute<Src, Dst>(src: Src) -> Dst;

/// Types with a built-in dereference operator in runtime MIR: references and raw pointers.
/// Restricts `aggregate_raw_ptr` to pointer types, as rustc's own core does.
pub unsafe trait BuiltinDeref: Sized {
    type Pointee: crate::marker::PointeeSized;
}
unsafe impl<T: crate::marker::PointeeSized> BuiltinDeref for &mut T { type Pointee = T; }
unsafe impl<T: crate::marker::PointeeSized> BuiltinDeref for &T { type Pointee = T; }
unsafe impl<T: crate::marker::PointeeSized> BuiltinDeref for *mut T { type Pointee = T; }
unsafe impl<T: crate::marker::PointeeSized> BuiltinDeref for *const T { type Pointee = T; }

/// Builds a (possibly wide) pointer from a data pointer and its metadata. Lowers in MIR to
/// `Rvalue::Aggregate(AggregateKind::RawPtr)`.
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn aggregate_raw_ptr<P: BuiltinDeref, D, M>(data: D, meta: M) -> P
where
    <P as BuiltinDeref>::Pointee: crate::ptr::Pointee<Metadata = M>;

/// The metadata of a (possibly wide) pointer. Lowers in MIR to `UnOp::PtrMetadata`.
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn ptr_metadata<P: crate::ptr::Pointee<Metadata = M> + crate::marker::PointeeSized, M>(ptr: *const P) -> M;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn read_via_copy<T>(ptr: *const T) -> T;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn write_via_move<T>(ptr: *mut T, value: T);

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn copy_nonoverlapping<T>(src: *const T, dst: *mut T, count: usize);

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn copy<T>(src: *const T, dst: *mut T, count: usize);

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn write_bytes<T>(dst: *mut T, val: u8, count: usize);

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn arith_offset<T>(dst: *const T, offset: isize) -> *const T;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn volatile_load<T>(src: *const T) -> T;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn volatile_store<T>(dst: *mut T, val: T);

#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn assert_inhabited<T>();

#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn assert_zero_valid<T>();

#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn assert_mem_uninitialized_valid<T>();

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn unreachable() -> !;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn abort() -> !;

#[lang = "discriminant_kind"]
pub trait DiscriminantKind {
    #[lang = "discriminant_type"]
    type Discriminant: Clone + Copy + crate::fmt::Debug + Eq + PartialEq + crate::hash::Hash + crate::cmp::PartialOrd + crate::cmp::Ord;
}

#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn discriminant_value<T>(v: &T) -> <T as DiscriminantKind>::Discriminant;

/// The byte offset of field `field` of variant `variant` of `T`. What `mem::offset_of!` expands to.
#[rustc_intrinsic]
#[lang = "offset_of"]
pub const fn offset_of<T: crate::marker::PointeeSized>(variant: u32, field: u32) -> usize;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn size_of_val<T: ?Sized>(value: *const T) -> usize;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const unsafe fn align_of_val<T: ?Sized>(value: *const T) -> usize;

#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn type_id<T: ?Sized + 'static>() -> crate::any::TypeId;

#[rustc_intrinsic]
#[rustc_nounwind]
pub fn sqrtf32(x: f32) -> f32;
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn sqrtf64(x: f64) -> f64;
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn logf32(x: f32) -> f32;
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn expf32(x: f32) -> f32;
