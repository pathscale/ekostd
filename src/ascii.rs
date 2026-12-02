//! ASCII utilities and compatibility with the former standard library extension trait.

pub use core::ascii::*;

use alloc::string::String;
use alloc::vec::Vec;

/// ASCII operations retained for compatibility with older Rust crates.
///
/// ASCII case conversion leaves non-ASCII characters and bytes unchanged.
/// Prefer the inherent methods on the corresponding primitive types in new code.
pub trait AsciiExt {
    /// The owned type returned by case conversions.
    type Owned;

    fn is_ascii(&self) -> bool;
    fn to_ascii_uppercase(&self) -> Self::Owned;
    fn to_ascii_lowercase(&self) -> Self::Owned;
    fn eq_ignore_ascii_case(&self, other: &Self) -> bool;
    fn make_ascii_uppercase(&mut self);
    fn make_ascii_lowercase(&mut self);
}

impl AsciiExt for str {
    type Owned = String;

    fn is_ascii(&self) -> bool {
        str::is_ascii(self)
    }

    fn to_ascii_uppercase(&self) -> String {
        str::to_ascii_uppercase(self)
    }

    fn to_ascii_lowercase(&self) -> String {
        str::to_ascii_lowercase(self)
    }

    fn eq_ignore_ascii_case(&self, other: &Self) -> bool {
        str::eq_ignore_ascii_case(self, other)
    }

    fn make_ascii_uppercase(&mut self) {
        str::make_ascii_uppercase(self);
    }

    fn make_ascii_lowercase(&mut self) {
        str::make_ascii_lowercase(self);
    }
}

impl AsciiExt for [u8] {
    type Owned = Vec<u8>;

    fn is_ascii(&self) -> bool {
        <[u8]>::is_ascii(self)
    }

    fn to_ascii_uppercase(&self) -> Vec<u8> {
        let mut bytes = Vec::from(self);
        <[u8]>::make_ascii_uppercase(&mut bytes);
        bytes
    }

    fn to_ascii_lowercase(&self) -> Vec<u8> {
        let mut bytes = Vec::from(self);
        <[u8]>::make_ascii_lowercase(&mut bytes);
        bytes
    }

    fn eq_ignore_ascii_case(&self, other: &Self) -> bool {
        <[u8]>::eq_ignore_ascii_case(self, other)
    }

    fn make_ascii_uppercase(&mut self) {
        <[u8]>::make_ascii_uppercase(self);
    }

    fn make_ascii_lowercase(&mut self) {
        <[u8]>::make_ascii_lowercase(self);
    }
}

impl AsciiExt for u8 {
    type Owned = u8;

    fn is_ascii(&self) -> bool {
        u8::is_ascii(self)
    }

    fn to_ascii_uppercase(&self) -> u8 {
        u8::to_ascii_uppercase(self)
    }

    fn to_ascii_lowercase(&self) -> u8 {
        u8::to_ascii_lowercase(self)
    }

    fn eq_ignore_ascii_case(&self, other: &Self) -> bool {
        u8::eq_ignore_ascii_case(self, other)
    }

    fn make_ascii_uppercase(&mut self) {
        *self = u8::to_ascii_uppercase(self);
    }

    fn make_ascii_lowercase(&mut self) {
        *self = u8::to_ascii_lowercase(self);
    }
}

impl AsciiExt for char {
    type Owned = char;

    fn is_ascii(&self) -> bool {
        char::is_ascii(self)
    }

    fn to_ascii_uppercase(&self) -> char {
        char::to_ascii_uppercase(self)
    }

    fn to_ascii_lowercase(&self) -> char {
        char::to_ascii_lowercase(self)
    }

    fn eq_ignore_ascii_case(&self, other: &Self) -> bool {
        char::eq_ignore_ascii_case(self, other)
    }

    fn make_ascii_uppercase(&mut self) {
        *self = char::to_ascii_uppercase(self);
    }

    fn make_ascii_lowercase(&mut self) {
        *self = char::to_ascii_lowercase(self);
    }
}
