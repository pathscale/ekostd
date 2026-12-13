use crate::marker::{Copy, Unpin};
use crate::ops::{CoerceUnsized, Deref, DerefMut, DispatchFromDyn};

#[lang = "pin"]
#[fundamental]
#[repr(transparent)]
pub struct Pin<Ptr> { pub pointer: Ptr }

impl<Ptr: crate::ops::LegacyReceiver> crate::ops::LegacyReceiver for Pin<Ptr> {}

impl<P, U> CoerceUnsized<Pin<U>> for Pin<P> where P: CoerceUnsized<U> {}
impl<P, U> DispatchFromDyn<Pin<U>> for Pin<P> where P: DispatchFromDyn<U> {}

impl<P, T: ?Sized + Unpin> Pin<P> where P: Deref<Target = T> {
    pub fn new(pointer: P) -> Self { Self { pointer } }
    pub fn into_inner(self) -> P { self.pointer }
}
impl<P> Pin<P> where P: Deref {
    #[lang = "new_unchecked"]
    pub unsafe fn new_unchecked(pointer: P) -> Self { Self { pointer } }
    pub fn as_ref(&self) -> Pin<&P::Target> { Pin { pointer: self.pointer.deref() } }
    pub fn get_ref(&self) -> &P::Target { self.pointer.deref() }
}
impl<P> Pin<P> where P: DerefMut {
    pub fn as_mut(&mut self) -> Pin<&mut P::Target> { Pin { pointer: self.pointer.deref_mut() } }
    pub fn set(&mut self, value: P::Target) where P::Target: Sized {
        unsafe { *self.as_mut().get_unchecked_mut() = value }
    }
    pub unsafe fn into_inner_unchecked(self) -> P { self.pointer }
}
impl<P: Deref> Deref for Pin<P> {
    type Target = P::Target;
    fn deref(&self) -> &Self::Target { self.pointer.deref() }
}
impl<P: DerefMut, T: ?Sized + Unpin> DerefMut for Pin<P> where P: DerefMut<Target = T> {
    fn deref_mut(&mut self) -> &mut Self::Target { self.pointer.deref_mut() }
}
impl<P: Copy> Copy for Pin<P> {}
impl<P: crate::clone::Clone> crate::clone::Clone for Pin<P> {
    fn clone(&self) -> Self { Self { pointer: self.pointer.clone() } }
}

/// Pins a value on the stack.
pub macro pin($value:expr $(,)?) {
    $crate::pin::Pin {
        pointer: &mut { $value },
    }
}

impl<'a, T: ?Sized> Pin<&'a T> {
    pub unsafe fn map_unchecked<U: ?Sized, F: crate::ops::FnOnce(&T) -> &U>(self, func: F) -> Pin<&'a U> {
        Pin { pointer: func(self.pointer) }
    }
}

impl<'a, T: ?Sized> Pin<&'a mut T> {
    pub fn get_mut(self) -> &'a mut T where T: Unpin { self.pointer }
    pub unsafe fn get_unchecked_mut(self) -> &'a mut T { self.pointer }
    pub unsafe fn map_unchecked_mut<U: ?Sized, F: crate::ops::FnOnce(&mut T) -> &mut U>(self, func: F) -> Pin<&'a mut U> {
        Pin { pointer: func(self.pointer) }
    }
    pub fn into_ref(self) -> Pin<&'a T> { Pin { pointer: self.pointer } }
}
