use crate::clone::Clone;
use crate::cmp::{Eq, Ord, Ordering, PartialEq, PartialOrd};
use crate::marker::Copy;
use crate::option::Option::{self, Some};

const TYPE_ID_WORDS: usize = 16 / crate::mem::size_of::<*const ()>();

#[lang = "type_id"]
// As in Rust: an array of pointers, because the compiler's const evaluator writes the `type_id` intrinsic result with provenance in the first
// element. At runtime the pointers hold the bits of a 128-bit hash of the type.
pub struct TypeId { data: [*const (); TYPE_ID_WORDS] }
unsafe impl crate::marker::Send for TypeId {}
unsafe impl crate::marker::Sync for TypeId {}
impl TypeId {
    fn as_u128(&self) -> u128 {
        // Assemble the 128-bit id from pointer-sized integer words rather than
        // transmuting an aggregate struct directly to `u128`.
        let mut out = 0u128;
        let bits = (crate::mem::size_of::<*const ()>() * 8) as u32;
        let mut i = 0usize;
        while i < TYPE_ID_WORDS {
            out = out | ((self.data[i] as usize as u128) << (i as u32 * bits));
            i = i + 1;
        }
        out
    }
}
impl TypeId {
    pub const fn of<T: ?Sized + 'static>() -> TypeId {
        const { crate::intrinsics::type_id::<T>() }
    }
}
impl Copy for TypeId {}
impl Clone for TypeId { fn clone(&self) -> Self { *self } }
impl PartialEq for TypeId {
    fn eq(&self, other: &Self) -> bool {
        let mut i = 0usize;
        while i < TYPE_ID_WORDS {
            if (self.data[i] as usize) != (other.data[i] as usize) {
                return false;
            }
            i = i + 1;
        }
        true
    }
}
impl Eq for TypeId {}
impl PartialOrd for TypeId { fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) } }
impl Ord for TypeId {
    fn cmp(&self, other: &Self) -> Ordering {
        let mut i = TYPE_ID_WORDS;
        while i > 0 {
            i = i - 1;
            let a = self.data[i] as usize;
            let b = other.data[i] as usize;
            if a < b {
                return Ordering::Less;
            }
            if a > b {
                return Ordering::Greater;
            }
        }
        Ordering::Equal
    }
}
impl crate::hash::Hash for TypeId {
    fn hash<H: crate::hash::Hasher>(&self, state: &mut H) {
        let low = if crate::mem::size_of::<*const ()>() >= 8 {
            self.data[0] as usize as u64
        } else {
            (self.data[0] as usize as u64) | ((self.data[1] as usize as u64) << 32)
        };
        low.hash(state);
    }
}
impl crate::fmt::Debug for TypeId {
    fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
        f.debug_struct("TypeId").field("t", &self.as_u128()).finish()
    }
}

pub trait Any: 'static {
    fn type_id(&self) -> TypeId;
}
impl<T: 'static + ?Sized> Any for T {
    fn type_id(&self) -> TypeId { TypeId::of::<T>() }
}
pub const fn type_name<T: ?Sized>() -> &'static str { "<type>" }

impl crate::fmt::Debug for dyn Any {
    fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result { f.write_str("Any { .. }") }
}
impl crate::fmt::Debug for dyn Any + crate::marker::Send {
    fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result { f.write_str("Any { .. }") }
}
impl crate::fmt::Debug for dyn Any + crate::marker::Send + crate::marker::Sync {
    fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result { f.write_str("Any { .. }") }
}

impl dyn Any {
    #[inline]
    pub fn is<T: Any>(&self) -> bool {
        self.type_id() == TypeId::of::<T>()
    }
    #[inline]
    pub fn downcast_ref<T: Any>(&self) -> Option<&T> {
        if self.is::<T>() { Some(unsafe { &*(self as *const dyn Any as *const T) }) } else { Option::None }
    }
    #[inline]
    pub fn downcast_mut<T: Any>(&mut self) -> Option<&mut T> {
        if self.is::<T>() { Some(unsafe { &mut *(self as *mut dyn Any as *mut T) }) } else { Option::None }
    }
}

impl dyn Any + crate::marker::Send {
    #[inline]
    pub fn is<T: Any>(&self) -> bool { <dyn Any>::is::<T>(self) }
    #[inline]
    pub fn downcast_ref<T: Any>(&self) -> Option<&T> { <dyn Any>::downcast_ref::<T>(self) }
    #[inline]
    pub fn downcast_mut<T: Any>(&mut self) -> Option<&mut T> { <dyn Any>::downcast_mut::<T>(self) }
}

impl dyn Any + crate::marker::Send + crate::marker::Sync {
    #[inline]
    pub fn is<T: Any>(&self) -> bool { <dyn Any>::is::<T>(self) }
    #[inline]
    pub fn downcast_ref<T: Any>(&self) -> Option<&T> { <dyn Any>::downcast_ref::<T>(self) }
    #[inline]
    pub fn downcast_mut<T: Any>(&mut self) -> Option<&mut T> { <dyn Any>::downcast_mut::<T>(self) }
}
