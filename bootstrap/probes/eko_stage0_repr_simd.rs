//! Compiler feature probe (see probes/README.md). Compiled alone by `cargo vip build --language-roots`;
//! the language crates see `cfg(eko_stage0_repr_simd)` under stage 0 `rustc`, while `ekod`
//! compiles `core` directly from `language_roots` without probe cfgs.
#![feature(no_core, lang_items, repr_simd)]
#![no_core]
#![allow(internal_features)]

#[lang = "pointee_sized"]
pub trait PointeeSized {}
#[lang = "meta_sized"]
pub trait MetaSized: PointeeSized {}
#[lang = "sized"]
pub trait Sized: MetaSized {}
#[lang = "copy"]
pub trait Copy {}

#[repr(simd)]
pub struct ProbeSimd([u8; 16]);
