//! Atomic synchronization primitives.
pub mod atomic {
    /// The older name for `core::hint::spin_loop`.
    pub fn spin_loop_hint() { crate::hint::spin_loop() }
use crate::cell::UnsafeCell;
use crate::clone::Clone;
use crate::cmp::{Eq, PartialEq};
use crate::intrinsics::{self, AtomicOrdering as IOrd};
use crate::marker::{Copy, Send, Sync};
use crate::ops::FnMut;
use crate::option::Option::{self, None, Some};
use crate::result::Result::{self, Err, Ok};

#[repr(u32)]
pub enum Ordering { Relaxed = 0, Release = 1, Acquire = 2, AcqRel = 3, SeqCst = 4 }
impl Copy for Ordering {}
impl Clone for Ordering { fn clone(&self) -> Self { *self } }
impl PartialEq for Ordering {
    fn eq(&self, other: &Self) -> bool { (*self as u32) == (*other as u32) }
}
impl Eq for Ordering {}

macro_rules! load { ($p:expr,$t:ty,$o:ident) => { unsafe { intrinsics::atomic_load::<$t, {IOrd::$o}>($p) } } }
macro_rules! store { ($p:expr,$v:expr,$t:ty,$o:ident) => { unsafe { intrinsics::atomic_store::<$t, {IOrd::$o}>($p,$v) } } }
macro_rules! xchg { ($p:expr,$v:expr,$t:ty,$o:ident) => { unsafe { intrinsics::atomic_xchg::<$t, {IOrd::$o}>($p,$v) } } }
macro_rules! cx { ($intr:ident,$p:expr,$old:expr,$new:expr,$t:ty,$s:expr,$f:expr) => {{
    let (v,ok) = match ($s,$f) {
        (Ordering::Relaxed,Ordering::Relaxed)=>unsafe{intrinsics::$intr::<$t,{IOrd::Relaxed},{IOrd::Relaxed}>($p,$old,$new)},
        (Ordering::Relaxed,Ordering::Acquire)=>unsafe{intrinsics::$intr::<$t,{IOrd::Relaxed},{IOrd::Acquire}>($p,$old,$new)},
        (Ordering::Acquire,Ordering::Relaxed)=>unsafe{intrinsics::$intr::<$t,{IOrd::Acquire},{IOrd::Relaxed}>($p,$old,$new)},
        (Ordering::Acquire,Ordering::Acquire)=>unsafe{intrinsics::$intr::<$t,{IOrd::Acquire},{IOrd::Acquire}>($p,$old,$new)},
        (Ordering::Release,Ordering::Relaxed)=>unsafe{intrinsics::$intr::<$t,{IOrd::Release},{IOrd::Relaxed}>($p,$old,$new)},
        (Ordering::AcqRel,Ordering::Relaxed)=>unsafe{intrinsics::$intr::<$t,{IOrd::AcqRel},{IOrd::Relaxed}>($p,$old,$new)},
        (Ordering::AcqRel,Ordering::Acquire)=>unsafe{intrinsics::$intr::<$t,{IOrd::AcqRel},{IOrd::Acquire}>($p,$old,$new)},
        (Ordering::SeqCst,Ordering::Relaxed)=>unsafe{intrinsics::$intr::<$t,{IOrd::SeqCst},{IOrd::Relaxed}>($p,$old,$new)},
        (Ordering::SeqCst,Ordering::Acquire)=>unsafe{intrinsics::$intr::<$t,{IOrd::SeqCst},{IOrd::Acquire}>($p,$old,$new)},
        (Ordering::SeqCst,Ordering::SeqCst)=>unsafe{intrinsics::$intr::<$t,{IOrd::SeqCst},{IOrd::SeqCst}>($p,$old,$new)},
        (Ordering::Relaxed,Ordering::SeqCst)=>unsafe{intrinsics::$intr::<$t,{IOrd::Relaxed},{IOrd::SeqCst}>($p,$old,$new)},
        (Ordering::Acquire,Ordering::SeqCst)=>unsafe{intrinsics::$intr::<$t,{IOrd::Acquire},{IOrd::SeqCst}>($p,$old,$new)},
        (Ordering::Release,Ordering::Acquire)=>unsafe{intrinsics::$intr::<$t,{IOrd::Release},{IOrd::Acquire}>($p,$old,$new)},
        (Ordering::Release,Ordering::SeqCst)=>unsafe{intrinsics::$intr::<$t,{IOrd::Release},{IOrd::SeqCst}>($p,$old,$new)},
        (Ordering::AcqRel,Ordering::SeqCst)=>unsafe{intrinsics::$intr::<$t,{IOrd::AcqRel},{IOrd::SeqCst}>($p,$old,$new)},
        // Remaining pairs have a failure ordering of Release or AcqRel, which Rust rejects.
        _=>panic!("invalid compare_exchange ordering")
    };
    if ok { Ok(v) } else { Err(v) }
} } }

#[repr(transparent)] pub struct AtomicBool(UnsafeCell<u8>);
unsafe impl Sync for AtomicBool {}
impl AtomicBool {
    pub const fn new(v: bool) -> Self { Self(UnsafeCell::new(v as u8)) }
    pub fn load(&self,o:Ordering)->bool { (match o { Ordering::Relaxed=>load!(self.0.get(),u8,Relaxed), Ordering::Acquire=>load!(self.0.get(),u8,Acquire), Ordering::SeqCst=>load!(self.0.get(),u8,SeqCst), _=>panic!("invalid load ordering") }) != 0 }
    pub fn store(&self,v:bool,o:Ordering) { let v = v as u8; match o { Ordering::Relaxed=>store!(self.0.get(),v,u8,Relaxed), Ordering::Release=>store!(self.0.get(),v,u8,Release), Ordering::SeqCst=>store!(self.0.get(),v,u8,SeqCst), _=>panic!("invalid store ordering") } }
    pub fn swap(&self,v:bool,o:Ordering)->bool { let v = v as u8; (match o { Ordering::Relaxed=>xchg!(self.0.get(),v,u8,Relaxed), Ordering::Release=>xchg!(self.0.get(),v,u8,Release), Ordering::Acquire=>xchg!(self.0.get(),v,u8,Acquire), Ordering::AcqRel=>xchg!(self.0.get(),v,u8,AcqRel), Ordering::SeqCst=>xchg!(self.0.get(),v,u8,SeqCst) }) != 0 }
    pub fn compare_exchange(&self,old:bool,new:bool,s:Ordering,f:Ordering)->Result<bool,bool> { match cx!(atomic_cxchg,self.0.get(),old as u8,new as u8,u8,s,f) { Ok(v)=>Ok(v!=0), Err(v)=>Err(v!=0) } }
    pub fn compare_exchange_weak(&self,old:bool,new:bool,s:Ordering,f:Ordering)->Result<bool,bool> { match cx!(atomic_cxchgweak,self.0.get(),old as u8,new as u8,u8,s,f) { Ok(v)=>Ok(v!=0), Err(v)=>Err(v!=0) } }
    pub fn fetch_and(&self,v:bool,o:Ordering)->bool{let v=v as u8;(match o{Ordering::Relaxed=>unsafe{intrinsics::atomic_and::<u8,u8,{IOrd::Relaxed}>(self.0.get(),v)},Ordering::Release=>unsafe{intrinsics::atomic_and::<u8,u8,{IOrd::Release}>(self.0.get(),v)},Ordering::Acquire=>unsafe{intrinsics::atomic_and::<u8,u8,{IOrd::Acquire}>(self.0.get(),v)},Ordering::AcqRel=>unsafe{intrinsics::atomic_and::<u8,u8,{IOrd::AcqRel}>(self.0.get(),v)},Ordering::SeqCst=>unsafe{intrinsics::atomic_and::<u8,u8,{IOrd::SeqCst}>(self.0.get(),v)}})!=0}
    pub fn fetch_or(&self,v:bool,o:Ordering)->bool{let v=v as u8;(match o{Ordering::Relaxed=>unsafe{intrinsics::atomic_or::<u8,u8,{IOrd::Relaxed}>(self.0.get(),v)},Ordering::Release=>unsafe{intrinsics::atomic_or::<u8,u8,{IOrd::Release}>(self.0.get(),v)},Ordering::Acquire=>unsafe{intrinsics::atomic_or::<u8,u8,{IOrd::Acquire}>(self.0.get(),v)},Ordering::AcqRel=>unsafe{intrinsics::atomic_or::<u8,u8,{IOrd::AcqRel}>(self.0.get(),v)},Ordering::SeqCst=>unsafe{intrinsics::atomic_or::<u8,u8,{IOrd::SeqCst}>(self.0.get(),v)}})!=0}
    pub fn fetch_update<F:FnMut(bool)->Option<bool>>(&self,s:Ordering,f:Ordering,mut fun:F)->Result<bool,bool> { let mut cur=self.load(f); loop { match fun(cur) { None=>return Err(cur), Some(n)=>match self.compare_exchange_weak(cur,n,s,f) { Ok(v)=>return Ok(v),Err(v)=>cur=v } } } }
    pub fn try_update<F:FnMut(bool)->Option<bool>>(&self,s:Ordering,f:Ordering,mut fun:F)->Result<bool,bool> { self.fetch_update(s,f,&mut fun) }
}

macro_rules! atomic_int { ($name:ident,$t:ty) => {
    #[repr(transparent)] pub struct $name(UnsafeCell<$t>); unsafe impl Sync for $name {}
    impl $name {
        pub const fn new(v:$t)->Self{Self(UnsafeCell::new(v))}
        pub const fn as_ptr(&self)->*mut $t{self.0.get()}
        pub fn load(&self,o:Ordering)->$t{match o{Ordering::Relaxed=>load!(self.0.get(),$t,Relaxed),Ordering::Acquire=>load!(self.0.get(),$t,Acquire),Ordering::SeqCst=>load!(self.0.get(),$t,SeqCst),_=>panic!("invalid load ordering")}}
        pub fn store(&self,v:$t,o:Ordering){match o{Ordering::Relaxed=>store!(self.0.get(),v,$t,Relaxed),Ordering::Release=>store!(self.0.get(),v,$t,Release),Ordering::SeqCst=>store!(self.0.get(),v,$t,SeqCst),_=>panic!("invalid store ordering")}}
        pub fn swap(&self,v:$t,o:Ordering)->$t{match o{Ordering::Relaxed=>xchg!(self.0.get(),v,$t,Relaxed),Ordering::Release=>xchg!(self.0.get(),v,$t,Release),Ordering::Acquire=>xchg!(self.0.get(),v,$t,Acquire),Ordering::AcqRel=>xchg!(self.0.get(),v,$t,AcqRel),Ordering::SeqCst=>xchg!(self.0.get(),v,$t,SeqCst)}}
        pub fn compare_exchange(&self,a:$t,b:$t,s:Ordering,f:Ordering)->Result<$t,$t>{cx!(atomic_cxchg,self.0.get(),a,b,$t,s,f)}
        pub fn compare_exchange_weak(&self,a:$t,b:$t,s:Ordering,f:Ordering)->Result<$t,$t>{cx!(atomic_cxchgweak,self.0.get(),a,b,$t,s,f)}
        pub fn fetch_add(&self,v:$t,o:Ordering)->$t{match o{Ordering::Relaxed=>unsafe{intrinsics::atomic_xadd::<$t,$t,{IOrd::Relaxed}>(self.0.get(),v)},Ordering::Release=>unsafe{intrinsics::atomic_xadd::<$t,$t,{IOrd::Release}>(self.0.get(),v)},Ordering::Acquire=>unsafe{intrinsics::atomic_xadd::<$t,$t,{IOrd::Acquire}>(self.0.get(),v)},Ordering::AcqRel=>unsafe{intrinsics::atomic_xadd::<$t,$t,{IOrd::AcqRel}>(self.0.get(),v)},Ordering::SeqCst=>unsafe{intrinsics::atomic_xadd::<$t,$t,{IOrd::SeqCst}>(self.0.get(),v)}}}
        pub fn fetch_sub(&self,v:$t,o:Ordering)->$t{match o{Ordering::Relaxed=>unsafe{intrinsics::atomic_xsub::<$t,$t,{IOrd::Relaxed}>(self.0.get(),v)},Ordering::Release=>unsafe{intrinsics::atomic_xsub::<$t,$t,{IOrd::Release}>(self.0.get(),v)},Ordering::Acquire=>unsafe{intrinsics::atomic_xsub::<$t,$t,{IOrd::Acquire}>(self.0.get(),v)},Ordering::AcqRel=>unsafe{intrinsics::atomic_xsub::<$t,$t,{IOrd::AcqRel}>(self.0.get(),v)},Ordering::SeqCst=>unsafe{intrinsics::atomic_xsub::<$t,$t,{IOrd::SeqCst}>(self.0.get(),v)}}}
        pub fn fetch_and(&self,v:$t,o:Ordering)->$t{match o{Ordering::Relaxed=>unsafe{intrinsics::atomic_and::<$t,$t,{IOrd::Relaxed}>(self.0.get(),v)},Ordering::Release=>unsafe{intrinsics::atomic_and::<$t,$t,{IOrd::Release}>(self.0.get(),v)},Ordering::Acquire=>unsafe{intrinsics::atomic_and::<$t,$t,{IOrd::Acquire}>(self.0.get(),v)},Ordering::AcqRel=>unsafe{intrinsics::atomic_and::<$t,$t,{IOrd::AcqRel}>(self.0.get(),v)},Ordering::SeqCst=>unsafe{intrinsics::atomic_and::<$t,$t,{IOrd::SeqCst}>(self.0.get(),v)}}}
        pub fn fetch_or(&self,v:$t,o:Ordering)->$t{match o{Ordering::Relaxed=>unsafe{intrinsics::atomic_or::<$t,$t,{IOrd::Relaxed}>(self.0.get(),v)},Ordering::Release=>unsafe{intrinsics::atomic_or::<$t,$t,{IOrd::Release}>(self.0.get(),v)},Ordering::Acquire=>unsafe{intrinsics::atomic_or::<$t,$t,{IOrd::Acquire}>(self.0.get(),v)},Ordering::AcqRel=>unsafe{intrinsics::atomic_or::<$t,$t,{IOrd::AcqRel}>(self.0.get(),v)},Ordering::SeqCst=>unsafe{intrinsics::atomic_or::<$t,$t,{IOrd::SeqCst}>(self.0.get(),v)}}}
        pub fn fetch_update<F:FnMut($t)->Option<$t>>(&self,s:Ordering,f:Ordering,mut fun:F)->Result<$t,$t>{let mut cur=self.load(f);loop{match fun(cur){None=>return Err(cur),Some(n)=>match self.compare_exchange_weak(cur,n,s,f){Ok(v)=>return Ok(v),Err(v)=>cur=v}}}}
        pub fn try_update<F:FnMut($t)->Option<$t>>(&self,s:Ordering,f:Ordering,mut fun:F)->Result<$t,$t>{self.fetch_update(s,f,&mut fun)}
    }
} }
atomic_int!(AtomicU8,u8); atomic_int!(AtomicU16,u16); atomic_int!(AtomicU32,u32); atomic_int!(AtomicU64,u64);
atomic_int!(AtomicUsize,usize); atomic_int!(AtomicIsize,isize); atomic_int!(AtomicI32,i32); atomic_int!(AtomicI64,i64);
atomic_int!(AtomicI8,i8); atomic_int!(AtomicI16,i16);

/// The older initializer constants (deprecated in std, still used by crates such as
/// `autocfg`): each is the corresponding atomic holding zero or `false`.
pub const ATOMIC_BOOL_INIT: AtomicBool = AtomicBool::new(false);
pub const ATOMIC_USIZE_INIT: AtomicUsize = AtomicUsize::new(0);
pub const ATOMIC_ISIZE_INIT: AtomicIsize = AtomicIsize::new(0);

#[repr(transparent)] pub struct AtomicPtr<T>(UnsafeCell<*mut T>); unsafe impl<T> Sync for AtomicPtr<T> {} unsafe impl<T> Send for AtomicPtr<T> {}
impl<T> AtomicPtr<T> {
    pub const fn new(p:*mut T)->Self{Self(UnsafeCell::new(p))}
    pub fn load(&self,o:Ordering)->*mut T{match o{Ordering::Relaxed=>load!(self.0.get(),*mut T,Relaxed),Ordering::Acquire=>load!(self.0.get(),*mut T,Acquire),Ordering::SeqCst=>load!(self.0.get(),*mut T,SeqCst),_=>panic!("invalid load ordering")}}
    pub fn store(&self,p:*mut T,o:Ordering){match o{Ordering::Relaxed=>store!(self.0.get(),p,*mut T,Relaxed),Ordering::Release=>store!(self.0.get(),p,*mut T,Release),Ordering::SeqCst=>store!(self.0.get(),p,*mut T,SeqCst),_=>panic!("invalid store ordering")}}
    pub fn swap(&self,p:*mut T,o:Ordering)->*mut T{match o{Ordering::Relaxed=>xchg!(self.0.get(),p,*mut T,Relaxed),Ordering::Release=>xchg!(self.0.get(),p,*mut T,Release),Ordering::Acquire=>xchg!(self.0.get(),p,*mut T,Acquire),Ordering::AcqRel=>xchg!(self.0.get(),p,*mut T,AcqRel),Ordering::SeqCst=>xchg!(self.0.get(),p,*mut T,SeqCst)}}
    pub fn compare_exchange(&self,a:*mut T,b:*mut T,s:Ordering,f:Ordering)->Result<*mut T,*mut T>{cx!(atomic_cxchg,self.0.get(),a,b,*mut T,s,f)}
    pub fn compare_exchange_weak(&self,a:*mut T,b:*mut T,s:Ordering,f:Ordering)->Result<*mut T,*mut T>{cx!(atomic_cxchgweak,self.0.get(),a,b,*mut T,s,f)}
    pub fn fetch_update<F:FnMut(*mut T)->Option<*mut T>>(&self,s:Ordering,f:Ordering,mut fun:F)->Result<*mut T,*mut T>{let mut cur=self.load(f);loop{match fun(cur){None=>return Err(cur),Some(n)=>match self.compare_exchange_weak(cur,n,s,f){Ok(v)=>return Ok(v),Err(v)=>cur=v}}}}
    pub fn try_update<F:FnMut(*mut T)->Option<*mut T>>(&self,s:Ordering,f:Ordering,mut fun:F)->Result<*mut T,*mut T>{self.fetch_update(s,f,&mut fun)}
    pub fn fetch_ptr_add(&self, val: usize, order: Ordering) -> *mut T {
        self.fetch_byte_add(val.wrapping_mul(crate::mem::size_of::<T>()), order)
    }
    pub fn fetch_ptr_sub(&self, val: usize, order: Ordering) -> *mut T {
        self.fetch_byte_sub(val.wrapping_mul(crate::mem::size_of::<T>()), order)
    }
    pub fn fetch_byte_add(&self, val: usize, order: Ordering) -> *mut T {
        match order {
            Ordering::Relaxed => unsafe { intrinsics::atomic_xadd::<*mut T, usize, {IOrd::Relaxed}>(self.0.get(), val) },
            Ordering::Release => unsafe { intrinsics::atomic_xadd::<*mut T, usize, {IOrd::Release}>(self.0.get(), val) },
            Ordering::Acquire => unsafe { intrinsics::atomic_xadd::<*mut T, usize, {IOrd::Acquire}>(self.0.get(), val) },
            Ordering::AcqRel => unsafe { intrinsics::atomic_xadd::<*mut T, usize, {IOrd::AcqRel}>(self.0.get(), val) },
            Ordering::SeqCst => unsafe { intrinsics::atomic_xadd::<*mut T, usize, {IOrd::SeqCst}>(self.0.get(), val) },
        }
    }
    pub fn fetch_byte_sub(&self, val: usize, order: Ordering) -> *mut T {
        match order {
            Ordering::Relaxed => unsafe { intrinsics::atomic_xsub::<*mut T, usize, {IOrd::Relaxed}>(self.0.get(), val) },
            Ordering::Release => unsafe { intrinsics::atomic_xsub::<*mut T, usize, {IOrd::Release}>(self.0.get(), val) },
            Ordering::Acquire => unsafe { intrinsics::atomic_xsub::<*mut T, usize, {IOrd::Acquire}>(self.0.get(), val) },
            Ordering::AcqRel => unsafe { intrinsics::atomic_xsub::<*mut T, usize, {IOrd::AcqRel}>(self.0.get(), val) },
            Ordering::SeqCst => unsafe { intrinsics::atomic_xsub::<*mut T, usize, {IOrd::SeqCst}>(self.0.get(), val) },
        }
    }
    pub fn fetch_and(&self, val: usize, order: Ordering) -> *mut T {
        match order {
            Ordering::Relaxed => unsafe { intrinsics::atomic_and::<*mut T, usize, {IOrd::Relaxed}>(self.0.get(), val) },
            Ordering::Release => unsafe { intrinsics::atomic_and::<*mut T, usize, {IOrd::Release}>(self.0.get(), val) },
            Ordering::Acquire => unsafe { intrinsics::atomic_and::<*mut T, usize, {IOrd::Acquire}>(self.0.get(), val) },
            Ordering::AcqRel => unsafe { intrinsics::atomic_and::<*mut T, usize, {IOrd::AcqRel}>(self.0.get(), val) },
            Ordering::SeqCst => unsafe { intrinsics::atomic_and::<*mut T, usize, {IOrd::SeqCst}>(self.0.get(), val) },
        }
    }
    pub fn fetch_or(&self, val: usize, order: Ordering) -> *mut T {
        match order {
            Ordering::Relaxed => unsafe { intrinsics::atomic_or::<*mut T, usize, {IOrd::Relaxed}>(self.0.get(), val) },
            Ordering::Release => unsafe { intrinsics::atomic_or::<*mut T, usize, {IOrd::Release}>(self.0.get(), val) },
            Ordering::Acquire => unsafe { intrinsics::atomic_or::<*mut T, usize, {IOrd::Acquire}>(self.0.get(), val) },
            Ordering::AcqRel => unsafe { intrinsics::atomic_or::<*mut T, usize, {IOrd::AcqRel}>(self.0.get(), val) },
            Ordering::SeqCst => unsafe { intrinsics::atomic_or::<*mut T, usize, {IOrd::SeqCst}>(self.0.get(), val) },
        }
    }
    pub fn fetch_xor(&self, val: usize, order: Ordering) -> *mut T {
        match order {
            Ordering::Relaxed => unsafe { intrinsics::atomic_xor::<*mut T, usize, {IOrd::Relaxed}>(self.0.get(), val) },
            Ordering::Release => unsafe { intrinsics::atomic_xor::<*mut T, usize, {IOrd::Release}>(self.0.get(), val) },
            Ordering::Acquire => unsafe { intrinsics::atomic_xor::<*mut T, usize, {IOrd::Acquire}>(self.0.get(), val) },
            Ordering::AcqRel => unsafe { intrinsics::atomic_xor::<*mut T, usize, {IOrd::AcqRel}>(self.0.get(), val) },
            Ordering::SeqCst => unsafe { intrinsics::atomic_xor::<*mut T, usize, {IOrd::SeqCst}>(self.0.get(), val) },
        }
    }
}

pub fn fence(o:Ordering){match o{Ordering::Relaxed=>panic!("fence ordering cannot be Relaxed"),Ordering::Release=>unsafe{intrinsics::atomic_fence::<{IOrd::Release}>()},Ordering::Acquire=>unsafe{intrinsics::atomic_fence::<{IOrd::Acquire}>()},Ordering::AcqRel=>unsafe{intrinsics::atomic_fence::<{IOrd::AcqRel}>()},Ordering::SeqCst=>unsafe{intrinsics::atomic_fence::<{IOrd::SeqCst}>()}}}
pub fn compiler_fence(o:Ordering){match o{Ordering::Relaxed=>panic!("fence ordering cannot be Relaxed"),Ordering::Release=>unsafe{intrinsics::atomic_singlethreadfence::<{IOrd::Release}>()},Ordering::Acquire=>unsafe{intrinsics::atomic_singlethreadfence::<{IOrd::Acquire}>()},Ordering::AcqRel=>unsafe{intrinsics::atomic_singlethreadfence::<{IOrd::AcqRel}>()},Ordering::SeqCst=>unsafe{intrinsics::atomic_singlethreadfence::<{IOrd::SeqCst}>()}}}
}

macro_rules! atomic_get_mut {
    ($($name:path, $t:ty);*) => {$(
        impl $name {
            /// Exclusive access needs no atomic operation.
            pub fn get_mut(&mut self) -> &mut $t {
                // `repr(transparent)` over a cell of `$t`: same address, same layout.
                unsafe { &mut *(self as *mut Self as *mut $t) }
            }
        }
    )*};
}
impl atomic::AtomicBool {
    /// Exclusive access needs no atomic operation. Only 0 and 1 are ever stored.
    pub fn get_mut(&mut self) -> &mut bool {
        unsafe { &mut *(self as *mut Self as *mut bool) }
    }
}
atomic_get_mut!(atomic::AtomicU8, u8; atomic::AtomicU16, u16; atomic::AtomicU32, u32; atomic::AtomicU64, u64; atomic::AtomicUsize, usize; atomic::AtomicIsize, isize);

macro_rules! atomic_fetch_max {
    ($($name:path, $t:ty);*) => {$(
        impl $name {
            /// Stores the larger of the current value and `value`; returns the previous value.
            pub fn fetch_max(&self, value: $t, order: atomic::Ordering) -> $t {
                let mut current = self.load(atomic::Ordering::Relaxed);
                loop {
                    let next = if current < value { value } else { current };
                    match self.compare_exchange(current, next, order, atomic::Ordering::Relaxed) {
                        Ok(previous) => return previous,
                        Err(actual) => current = actual,
                    }
                }
            }
        }
    )*};
}
atomic_fetch_max!(atomic::AtomicU8, u8; atomic::AtomicU16, u16; atomic::AtomicU32, u32; atomic::AtomicU64, u64; atomic::AtomicUsize, usize; atomic::AtomicIsize, isize; atomic::AtomicI32, i32; atomic::AtomicI64, i64);

impl<T> atomic::AtomicPtr<T> {
    /// Exclusive access needs no atomic operation.
    pub fn get_mut(&mut self) -> &mut *mut T {
        // `repr(transparent)` over a cell of `*mut T`: same address, same layout.
        unsafe { &mut *(self as *mut Self as *mut *mut T) }
    }
}

macro_rules! atomic_fetch_min {
    ($($name:path, $t:ty);*) => {$(
        impl $name {
            /// Stores the smaller of the current value and `value`; returns the previous value.
            pub fn fetch_min(&self, value: $t, order: atomic::Ordering) -> $t {
                let mut current = self.load(atomic::Ordering::Relaxed);
                loop {
                    let next = if current > value { value } else { current };
                    match self.compare_exchange(current, next, order, atomic::Ordering::Relaxed) {
                        Ok(previous) => return previous,
                        Err(actual) => current = actual,
                    }
                }
            }
        }
    )*};
}
atomic_fetch_min!(atomic::AtomicU8, u8; atomic::AtomicU16, u16; atomic::AtomicU32, u32; atomic::AtomicU64, u64; atomic::AtomicUsize, usize; atomic::AtomicIsize, isize; atomic::AtomicI32, i32; atomic::AtomicI64, i64);

macro_rules! atomic_value_traits {
    ($($name:path, $t:ty, $zero:expr);*) => {$(
        impl $name {
            /// Ownership needs no atomic operation.
            pub fn into_inner(self) -> $t { self.load(atomic::Ordering::Relaxed) }
        }
        impl crate::default::Default for $name {
            fn default() -> Self { <$name>::new($zero) }
        }
        impl crate::fmt::Debug for $name {
            fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
                crate::fmt::Debug::fmt(&self.load(atomic::Ordering::Relaxed), f)
            }
        }
    )*};
}
atomic_value_traits!(atomic::AtomicU8, u8, 0; atomic::AtomicU16, u16, 0; atomic::AtomicU32, u32, 0; atomic::AtomicU64, u64, 0; atomic::AtomicUsize, usize, 0; atomic::AtomicIsize, isize, 0; atomic::AtomicI32, i32, 0; atomic::AtomicI64, i64, 0; atomic::AtomicBool, bool, false; atomic::AtomicI8, i8, 0; atomic::AtomicI16, i16, 0);
atomic_get_mut!(atomic::AtomicI8, i8; atomic::AtomicI16, i16);
atomic_fetch_max!(atomic::AtomicI8, i8; atomic::AtomicI16, i16);
atomic_fetch_min!(atomic::AtomicI8, i8; atomic::AtomicI16, i16);

// Runs the atomic xor intrinsic on `$p` with the intrinsic ordering that matches `$o`.
macro_rules! atomic_xor_ordered {
    ($p:expr, $v:expr, $t:ty, $o:expr) => {{
        use crate::intrinsics::{atomic_xor, AtomicOrdering as IOrd};
        match $o {
            atomic::Ordering::Relaxed => unsafe { atomic_xor::<$t, $t, { IOrd::Relaxed }>($p, $v) },
            atomic::Ordering::Release => unsafe { atomic_xor::<$t, $t, { IOrd::Release }>($p, $v) },
            atomic::Ordering::Acquire => unsafe { atomic_xor::<$t, $t, { IOrd::Acquire }>($p, $v) },
            atomic::Ordering::AcqRel => unsafe { atomic_xor::<$t, $t, { IOrd::AcqRel }>($p, $v) },
            atomic::Ordering::SeqCst => unsafe { atomic_xor::<$t, $t, { IOrd::SeqCst }>($p, $v) },
        }
    }};
}

macro_rules! atomic_int_bit_ops {
    ($($name:path, $t:ty);*) => {$(
        impl $name {
            /// Bitwise xor with `value`; returns the previous value.
            pub fn fetch_xor(&self, value: $t, order: atomic::Ordering) -> $t {
                atomic_xor_ordered!(self.as_ptr(), value, $t, order)
            }
            /// Stores `!(current & value)`; returns the previous value.
            pub fn fetch_nand(&self, value: $t, order: atomic::Ordering) -> $t {
                let mut current = self.load(atomic::Ordering::Relaxed);
                loop {
                    match self.compare_exchange(current, !(current & value), order, atomic::Ordering::Relaxed) {
                        Ok(previous) => return previous,
                        Err(actual) => current = actual,
                    }
                }
            }
            /// Views the integer at `ptr` as an atomic. The caller keeps `ptr` aligned for `Self`,
            /// valid for `'a`, and accessed only atomically while the reference lives.
            pub const unsafe fn from_ptr<'a>(ptr: *mut $t) -> &'a Self {
                // `repr(transparent)` over a cell of `$t`: same layout.
                unsafe { &*(ptr as *mut Self) }
            }
        }
        impl crate::convert::From<$t> for $name {
            fn from(value: $t) -> Self { <$name>::new(value) }
        }
    )*};
}
atomic_int_bit_ops!(atomic::AtomicU8, u8; atomic::AtomicU16, u16; atomic::AtomicU32, u32; atomic::AtomicU64, u64; atomic::AtomicUsize, usize; atomic::AtomicIsize, isize; atomic::AtomicI32, i32; atomic::AtomicI64, i64; atomic::AtomicI8, i8; atomic::AtomicI16, i16);

impl atomic::AtomicBool {
    /// Pointer to the stored bool. Only 0 and 1 are ever stored.
    pub const fn as_ptr(&self) -> *mut bool {
        // `repr(transparent)` over a cell of one byte holding 0 or 1.
        self as *const Self as *mut bool
    }
    /// Views the bool at `ptr` as an atomic. The caller keeps `ptr` valid for `'a`
    /// and accessed only atomically while the reference lives.
    pub const unsafe fn from_ptr<'a>(ptr: *mut bool) -> &'a Self {
        unsafe { &*(ptr as *mut Self) }
    }
    /// Logical xor with `value`; returns the previous value.
    pub fn fetch_xor(&self, value: bool, order: atomic::Ordering) -> bool {
        // 0 or 1 xor 0 or 1 stays 0 or 1.
        atomic_xor_ordered!(self.as_ptr() as *mut u8, value as u8, u8, order) != 0
    }
    /// Stores `!(current & value)`; returns the previous value.
    pub fn fetch_nand(&self, value: bool, order: atomic::Ordering) -> bool {
        let mut current = self.load(atomic::Ordering::Relaxed);
        loop {
            match self.compare_exchange(current, !(current & value), order, atomic::Ordering::Relaxed) {
                Ok(previous) => return previous,
                Err(actual) => current = actual,
            }
        }
    }
    /// Flips the value; returns the previous value.
    pub fn fetch_not(&self, order: atomic::Ordering) -> bool { self.fetch_xor(true, order) }
}
impl crate::convert::From<bool> for atomic::AtomicBool {
    fn from(value: bool) -> Self { Self::new(value) }
}

impl<T> atomic::AtomicPtr<T> {
    /// Pointer to the stored pointer.
    pub const fn as_ptr(&self) -> *mut *mut T {
        // `repr(transparent)` over a cell of `*mut T`: same address, same layout.
        self as *const Self as *mut *mut T
    }
    /// Views the pointer at `ptr` as an atomic. The caller keeps `ptr` aligned for `Self`,
    /// valid for `'a`, and accessed only atomically while the reference lives.
    pub const unsafe fn from_ptr<'a>(ptr: *mut *mut T) -> &'a Self {
        unsafe { &*(ptr as *mut Self) }
    }
    /// Ownership needs no atomic operation.
    pub fn into_inner(self) -> *mut T { self.load(atomic::Ordering::Relaxed) }
}
impl<T> crate::default::Default for atomic::AtomicPtr<T> {
    fn default() -> Self { Self::new(crate::ptr::null_mut()) }
}
impl<T> crate::convert::From<*mut T> for atomic::AtomicPtr<T> {
    fn from(p: *mut T) -> Self { Self::new(p) }
}
impl<T> crate::fmt::Debug for atomic::AtomicPtr<T> {
    fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
        crate::fmt::Debug::fmt(&self.load(atomic::Ordering::Relaxed), f)
    }
}

impl crate::fmt::Debug for atomic::Ordering {
    /// Prints the variant name.
    fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
        f.write_str(match self {
            atomic::Ordering::Relaxed => "Relaxed",
            atomic::Ordering::Release => "Release",
            atomic::Ordering::Acquire => "Acquire",
            atomic::Ordering::AcqRel => "AcqRel",
            atomic::Ordering::SeqCst => "SeqCst",
        })
    }
}
impl crate::hash::Hash for atomic::Ordering {
    /// Hashes the discriminant.
    fn hash<H: crate::hash::Hasher>(&self, state: &mut H) { state.write_u32(*self as u32) }
}
