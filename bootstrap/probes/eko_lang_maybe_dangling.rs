//! Compiler feature probe (see probes/README.md). Compiled alone by `cargo vip build --language-roots`;
//! the language crates see `cfg(eko_lang_maybe_dangling)` exactly when this file compiles.
#![feature(no_core, lang_items, rustc_attrs, intrinsics)]
#![no_core]
#![allow(internal_features)]

#[lang = "pointee_sized"]
pub trait PointeeSized {}
#[lang = "meta_sized"]
pub trait MetaSized: PointeeSized {}
#[lang = "sized"]
pub trait Sized: MetaSized {}

/// `MaybeDangling` is a lang item.
#[lang = "maybe_dangling"]
#[repr(transparent)]
pub struct MaybeDangling<P: PointeeSized>(P);
