//! Compiler feature probe (see probes/README.md). Compiled alone by `cargo vip build --language-roots`;
//! the language crates see `cfg(eko_lang_drop_glue)` exactly when this file compiles.
#![feature(no_core, lang_items, rustc_attrs, intrinsics)]
#![no_core]
#![allow(internal_features)]

#[lang = "pointee_sized"]
pub trait PointeeSized {}
#[lang = "meta_sized"]
pub trait MetaSized: PointeeSized {}
#[lang = "sized"]
pub trait Sized: MetaSized {}

/// The drop glue is its own lang item, called by `drop_in_place`.
#[lang = "drop_glue"]
unsafe fn drop_glue<T: PointeeSized>(_: &mut T) {}
