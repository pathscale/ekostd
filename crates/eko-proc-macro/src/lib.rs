//! `proc_macro` for third-party proc-macro crates EKO builds and runs (crate `proc_macro`; the
//! package is `eko-proc-macro`).
//!
//! The token model of rustc's proc_macro (TokenStream, TokenTree, Group, Ident, Punct, Literal,
//! Span, Delimiter, Spacing) as plain data in the macro's own heap. ekod links a proc-macro crate
//! with this library into a server program and runs it out of process: the compiler hands a call
//! its input and takes its output as bytes over a pipe (`__eko`), in the encoding of the
//! compiler's twin token model (frontend-relax relax-base/src/pm.rs); observable behaviour
//! (spacing, literal text, doc comments as #[doc], spans with 1-based line/column) is rustc's.
//! `to_string` is inherent on every token type as well as through Display, so token
//! comparisons in macros (`ident.to_string() == "pub"`) need no formatting machinery.
//!
//! `no_std` + `alloc`: the server needs only POSIX fd syscalls on its pipe fds, so a proc-macro
//! crate runs on ekostd (`core` + `alloc` + `eko-host-std`) with zero dependency on upstream Rust
//! stdlib or unwind.

#![no_std]

extern crate alloc;
extern crate eko;
#[cfg(feature = "host-std")]
extern crate std;

use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delimiter {
    Parenthesis,
    Brace,
    Bracket,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spacing {
    Joint,
    Alone,
}

/// A line/column position (1-based, columns in chars). `span.start().line()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineColumn {
    pub line: usize,
    pub column: usize,
}

impl LineColumn {
    pub fn line(&self) -> usize {
        self.line
    }
    pub fn column(&self) -> usize {
        self.column
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    lo: u32,
    hi: u32,
    sl: u32,
    sc: u32,
    el: u32,
    ec: u32,
    file: u32,
}

impl Span {
    pub fn call_site() -> Span {
        __eko::call_site()
    }
    pub fn mixed_site() -> Span {
        Span::call_site()
    }
    pub fn def_site() -> Span {
        Span::call_site()
    }
    /// A zero-width span immediately before this span, retaining its source context.
    pub fn start(&self) -> Span {
        Span { hi: self.lo, el: self.sl, ec: self.sc, ..*self }
    }
    /// A zero-width span immediately after this span, retaining its source context.
    pub fn end(&self) -> Span {
        Span { lo: self.hi, sl: self.el, sc: self.ec, ..*self }
    }
    pub fn line(&self) -> usize {
        self.sl as usize
    }
    pub fn column(&self) -> usize {
        self.sc as usize
    }
    pub fn join(&self, other: Span) -> Option<Span> {
        if self.file != other.file {
            return None;
        }
        let (a, b) = if self.lo <= other.lo { (*self, other) } else { (other, *self) };
        if b.hi >= a.hi {
            Some(Span { lo: a.lo, hi: b.hi, sl: a.sl, sc: a.sc, el: b.el, ec: b.ec, ..a })
        } else {
            Some(a)
        }
    }
    pub fn resolved_at(&self, _other: Span) -> Span {
        *self
    }
    pub fn located_at(&self, other: Span) -> Span {
        other
    }
    /// The source text is not kept with a span here (rustc may also answer None).
    pub fn source_text(&self) -> Option<String> {
        None
    }
    /// The span's byte range in its source (expansion text past the file's end).
    pub fn byte_range(&self) -> core::ops::Range<usize> {
        self.lo as usize..self.hi as usize
    }
    /// The path of the span's source file, for display (stable since 1.88). The compiler sends no
    /// file with a span yet, so it is empty, as rustc's is for a span of no real file.
    pub fn file(&self) -> String {
        String::new()
    }
    /// The local filesystem path of the span's source file (stable since 1.88).
    #[cfg(feature = "host-std")]
    pub fn local_file(&self) -> Option<std::path::PathBuf> {
        None
    }
}

/// A proc macro call is running (the server's bridge call); false in a build script
/// or program that links proc_macro as a library (proc-macro2 then takes its fallback).
pub fn is_available() -> bool {
    __eko::in_macro()
}

#[derive(Clone, Debug)]
pub struct Group {
    delim: Delimiter,
    stream: TokenStream,
    span: Span,
}

impl Group {
    pub fn new(delimiter: Delimiter, stream: TokenStream) -> Group {
        Group { delim: delimiter, stream, span: Span::call_site() }
    }
    pub fn delimiter(&self) -> Delimiter {
        self.delim
    }
    pub fn stream(&self) -> TokenStream {
        self.stream.clone()
    }
    /// The opening / closing delimiter's span (the group's own here: the bridge carries one span).
    pub fn span_open(&self) -> Span {
        self.span
    }
    pub fn span_close(&self) -> Span {
        self.span
    }
    pub fn span(&self) -> Span {
        self.span
    }
    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }
    pub fn to_string(&self) -> String {
        let mut s = String::new();
        print_group(self, &mut s);
        s
    }
}

#[derive(Clone, Debug)]
pub struct Ident {
    name: String,
    raw: bool,
    span: Span,
}

impl Ident {
    pub fn new(string: &str, span: Span) -> Ident {
        if string.len() > 2 && string.as_bytes()[0] == b'r' && string.as_bytes()[1] == b'#' {
            return Ident { name: String::from(&string[2..]), raw: true, span };
        }
        Ident { name: String::from(string), raw: false, span }
    }
    pub fn new_raw(string: &str, span: Span) -> Ident {
        Ident { name: String::from(string), raw: true, span }
    }
    pub fn span(&self) -> Span {
        self.span
    }
    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }
    pub fn to_string(&self) -> String {
        let mut s = String::new();
        if self.raw {
            s.push_str("r#");
        }
        s.push_str(&self.name);
        s
    }
}

#[derive(Debug)]
pub struct Punct {
    ch: char,
    spacing: Spacing,
    span: Span,
}

impl Clone for Punct {
    fn clone(&self) -> Punct {
        Punct { ch: self.ch, spacing: self.spacing, span: self.span }
    }
}

impl Punct {
    pub fn new(ch: char, spacing: Spacing) -> Punct {
        Punct { ch, spacing, span: Span::call_site() }
    }
    pub fn as_char(&self) -> char {
        self.ch
    }
    pub fn spacing(&self) -> Spacing {
        self.spacing
    }
    pub fn span(&self) -> Span {
        self.span
    }
    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }
    pub fn to_string(&self) -> String {
        let mut s = String::new();
        s.push(self.ch);
        s
    }
}

/// A literal, kept as its source text.
#[derive(Clone, Debug)]
pub struct Literal {
    text: String,
    span: Span,
}

fn push_u64(s: &mut String, mut n: u64) {
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    if n == 0 {
        s.push('0');
        return;
    }
    while n > 0 {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    while i < buf.len() {
        s.push(buf[i] as char);
        i += 1;
    }
}

/// u128 in decimal by long division over 32-bit limbs (no 128-bit division needed).
fn push_u128(s: &mut String, n: u128) {
    if n <= u64::MAX as u128 {
        push_u64(s, n as u64);
        return;
    }
    let mut limbs = [
        (n >> 96) as u32 as u64,
        (n >> 64) as u32 as u64,
        (n >> 32) as u32 as u64,
        n as u32 as u64,
    ];
    let mut digits = [0u8; 40];
    let mut k = 0;
    loop {
        let mut rem = 0u64;
        let mut zero = true;
        let mut j = 0;
        while j < 4 {
            let cur = (rem << 32) | limbs[j];
            limbs[j] = cur / 10;
            rem = cur % 10;
            if limbs[j] != 0 {
                zero = false;
            }
            j += 1;
        }
        digits[k] = b'0' + rem as u8;
        k += 1;
        if zero {
            break;
        }
    }
    while k > 0 {
        k -= 1;
        s.push(digits[k] as char);
    }
}

fn push_i128(s: &mut String, n: i128) {
    if n < 0 {
        s.push('-');
        push_u128(s, (n as u128).wrapping_neg());
    } else {
        push_u128(s, n as u128);
    }
}

/// How Literal's constructors spell a literal's text: rustc's library/proc_macro/src/escape.rs.
#[derive(Copy, Clone)]
struct EscapeOptions {
    /// Produce \'.
    escape_single_quote: bool,
    /// Produce \".
    escape_double_quote: bool,
    /// Produce \x escapes for non-ASCII, and use \x rather than \u for ASCII control characters.
    escape_nonascii: bool,
}

fn escape_bytes(bytes: &[u8], opt: EscapeOptions) -> String {
    let mut repr = String::new();
    if opt.escape_nonascii {
        for &byte in bytes {
            escape_single_byte(byte, opt, &mut repr);
        }
    } else {
        let mut rest = bytes;
        while !rest.is_empty() {
            let (valid, invalid) = match core::str::from_utf8(rest) {
                Ok(valid) => (valid, &rest[rest.len()..]),
                Err(error) => {
                    let (good, tail) = rest.split_at(error.valid_up_to());
                    let bad = error.error_len().unwrap_or(tail.len());
                    // SAFETY: `from_utf8` validated the first `valid_up_to` bytes.
                    (unsafe { core::str::from_utf8_unchecked(good) }, &tail[..bad])
                }
            };
            for ch in valid.chars() {
                escape_single_char(ch, opt, &mut repr);
            }
            for &byte in invalid {
                escape_single_byte(byte, opt, &mut repr);
            }
            rest = &rest[valid.len() + invalid.len()..];
        }
    }
    repr
}

fn escape_single_byte(byte: u8, opt: EscapeOptions, repr: &mut String) {
    if byte == b'\0' {
        repr.push_str("\\0");
    } else if (byte == b'\'' && !opt.escape_single_quote)
        || (byte == b'"' && !opt.escape_double_quote)
    {
        repr.push(byte as char);
    } else {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        match byte {
            b'\t' => repr.push_str("\\t"),
            b'\r' => repr.push_str("\\r"),
            b'\n' => repr.push_str("\\n"),
            b'\\' => repr.push_str("\\\\"),
            b'\'' => repr.push_str("\\'"),
            b'"' => repr.push_str("\\\""),
            0x20..=0x7e => repr.push(byte as char),
            _ => {
                repr.push_str("\\x");
                repr.push(HEX[(byte >> 4) as usize] as char);
                repr.push(HEX[(byte & 0xf) as usize] as char);
            }
        }
    }
}

fn escape_single_char(ch: char, opt: EscapeOptions, repr: &mut String) {
    if (ch == '\'' && !opt.escape_single_quote) || (ch == '"' && !opt.escape_double_quote) {
        repr.push(ch);
    } else {
        repr.extend(ch.escape_debug());
    }
}

fn delimited(open: &str, repr: String, close: char) -> Literal {
    let mut s = String::from(open);
    s.push_str(&repr);
    s.push(close);
    Literal::from_text(s)
}

macro_rules! int_lits {
    ($($suf:ident $unsuf:ident $t:ty, $name:literal, $wide:ident;)*) => {
        $(
            pub fn $suf(n: $t) -> Literal {
                let mut s = String::new();
                $wide(&mut s, n as _);
                s.push_str($name);
                Literal::from_text(s)
            }
            pub fn $unsuf(n: $t) -> Literal {
                let mut s = String::new();
                $wide(&mut s, n as _);
                Literal::from_text(s)
            }
        )*
    };
}

impl Literal {
    fn from_text(text: String) -> Literal {
        Literal { text, span: Span::call_site() }
    }
    int_lits! {
        u8_suffixed u8_unsuffixed u8, "u8", push_u128;
        u16_suffixed u16_unsuffixed u16, "u16", push_u128;
        u32_suffixed u32_unsuffixed u32, "u32", push_u128;
        u64_suffixed u64_unsuffixed u64, "u64", push_u128;
        u128_suffixed u128_unsuffixed u128, "u128", push_u128;
        usize_suffixed usize_unsuffixed usize, "usize", push_u128;
        i8_suffixed i8_unsuffixed i8, "i8", push_i128;
        i16_suffixed i16_unsuffixed i16, "i16", push_i128;
        i32_suffixed i32_unsuffixed i32, "i32", push_i128;
        i64_suffixed i64_unsuffixed i64, "i64", push_i128;
        i128_suffixed i128_unsuffixed i128, "i128", push_i128;
        isize_suffixed isize_unsuffixed isize, "isize", push_i128;
    }
    fn float_text(mut repr: String) -> String {
        let mut has_dot = false;
        for b in repr.as_bytes() {
            if *b == b'.' || *b == b'e' || *b == b'i' || *b == b'N' {
                has_dot = true;
            }
        }
        if !has_dot {
            repr.push_str(".0");
        }
        repr
    }
    pub fn f32_unsuffixed(n: f32) -> Literal {
        Literal::from_text(Literal::float_text(n.to_string()))
    }
    pub fn f32_suffixed(n: f32) -> Literal {
        let mut s = Literal::float_text(n.to_string());
        s.push_str("f32");
        Literal::from_text(s)
    }
    pub fn f64_unsuffixed(n: f64) -> Literal {
        Literal::from_text(Literal::float_text(n.to_string()))
    }
    pub fn f64_suffixed(n: f64) -> Literal {
        let mut s = Literal::float_text(n.to_string());
        s.push_str("f64");
        Literal::from_text(s)
    }
    pub fn string(string: &str) -> Literal {
        let escape = EscapeOptions {
            escape_single_quote: false,
            escape_double_quote: true,
            escape_nonascii: false,
        };
        delimited("\"", escape_bytes(string.as_bytes(), escape), '"')
    }
    pub fn character(ch: char) -> Literal {
        let escape = EscapeOptions {
            escape_single_quote: true,
            escape_double_quote: false,
            escape_nonascii: false,
        };
        delimited("'", escape_bytes(ch.encode_utf8(&mut [0u8; 4]).as_bytes(), escape), '\'')
    }
    pub fn byte_character(byte: u8) -> Literal {
        let escape = EscapeOptions {
            escape_single_quote: true,
            escape_double_quote: false,
            escape_nonascii: true,
        };
        delimited("b'", escape_bytes(&[byte], escape), '\'')
    }
    pub fn byte_string(bytes: &[u8]) -> Literal {
        let escape = EscapeOptions {
            escape_single_quote: false,
            escape_double_quote: true,
            escape_nonascii: true,
        };
        delimited("b\"", escape_bytes(bytes, escape), '"')
    }
    /// C string literal (stable since 1.79).
    pub fn c_string(string: &core::ffi::CStr) -> Literal {
        let escape = EscapeOptions {
            escape_single_quote: false,
            escape_double_quote: true,
            escape_nonascii: false,
        };
        delimited("c\"", escape_bytes(string.to_bytes(), escape), '"')
    }
    pub fn span(&self) -> Span {
        self.span
    }
    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }
    pub fn subspan<R: core::ops::RangeBounds<usize>>(&self, range: R) -> Option<Span> {
        let len = self.text.len();
        let start = match range.start_bound() {
            core::ops::Bound::Included(&n) => n,
            core::ops::Bound::Excluded(&n) => n.checked_add(1)?,
            core::ops::Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            core::ops::Bound::Included(&n) => n.checked_add(1)?,
            core::ops::Bound::Excluded(&n) => n,
            core::ops::Bound::Unbounded => len,
        };
        if start > end || end > len {
            return None;
        }
        let lo = self.span.lo.checked_add(u32::try_from(start).ok()?)?;
        let hi = self.span.lo.checked_add(u32::try_from(end).ok()?)?;
        if hi > self.span.hi {
            return None;
        }
        Some(Span { lo, hi, ..self.span })
    }
    pub fn to_string(&self) -> String {
        self.text.clone()
    }
}

#[derive(Clone, Debug)]
pub enum TokenTree {
    Group(Group),
    Ident(Ident),
    Punct(Punct),
    Literal(Literal),
}

impl TokenTree {
    pub fn span(&self) -> Span {
        match self {
            TokenTree::Group(t) => t.span,
            TokenTree::Ident(t) => t.span,
            TokenTree::Punct(t) => t.span,
            TokenTree::Literal(t) => t.span,
        }
    }
    pub fn set_span(&mut self, span: Span) {
        match self {
            TokenTree::Group(t) => t.span = span,
            TokenTree::Ident(t) => t.span = span,
            TokenTree::Punct(t) => t.span = span,
            TokenTree::Literal(t) => t.span = span,
        }
    }
    pub fn to_string(&self) -> String {
        match self {
            TokenTree::Group(t) => t.to_string(),
            TokenTree::Ident(t) => t.to_string(),
            TokenTree::Punct(t) => t.to_string(),
            TokenTree::Literal(t) => t.to_string(),
        }
    }
}

impl From<Group> for TokenTree {
    fn from(t: Group) -> TokenTree {
        TokenTree::Group(t)
    }
}
impl From<Ident> for TokenTree {
    fn from(t: Ident) -> TokenTree {
        TokenTree::Ident(t)
    }
}
impl From<Punct> for TokenTree {
    fn from(t: Punct) -> TokenTree {
        TokenTree::Punct(t)
    }
}
impl From<Literal> for TokenTree {
    fn from(t: Literal) -> TokenTree {
        TokenTree::Literal(t)
    }
}

#[derive(Clone, Debug)]
pub struct TokenStream {
    trees: Vec<TokenTree>,
}

impl Default for TokenStream {
    fn default() -> TokenStream {
        TokenStream::new()
    }
}

impl TokenStream {
    pub fn new() -> TokenStream {
        TokenStream { trees: Vec::new() }
    }
    pub fn is_empty(&self) -> bool {
        self.trees.is_empty()
    }
    pub fn expand_expr(&self) -> Result<TokenStream, ExpandError> {
        Err(ExpandError { _p: () })
    }
    pub fn to_string(&self) -> String {
        let mut s = String::new();
        print_trees(&self.trees, &mut s);
        s
    }
}

pub mod token_stream {
    use super::TokenTree;
    /// Iterator over a stream's trees (moves them out; kept reversed so `next` is a pop).
    #[derive(Clone, Debug)]
    pub struct IntoIter {
        pub(crate) rev: alloc::vec::Vec<TokenTree>,
    }
    impl Iterator for IntoIter {
        type Item = TokenTree;
        fn next(&mut self) -> Option<TokenTree> {
            self.rev.pop()
        }
        fn size_hint(&self) -> (usize, Option<usize>) {
            let len = self.rev.len();
            (len, Some(len))
        }
    }
    impl ExactSizeIterator for IntoIter {}
}

impl IntoIterator for TokenStream {
    type Item = TokenTree;
    type IntoIter = token_stream::IntoIter;
    fn into_iter(mut self) -> token_stream::IntoIter {
        let mut v = core::mem::replace(&mut self.trees, Vec::new());
        let mut rev = Vec::with_capacity(v.len());
        while let Some(t) = v.pop() {
            rev.push(t);
        }
        token_stream::IntoIter { rev }
    }
}

impl From<TokenTree> for TokenStream {
    fn from(t: TokenTree) -> TokenStream {
        let mut v = Vec::new();
        v.push(t);
        TokenStream { trees: v }
    }
}

impl Extend<TokenTree> for TokenStream {
    fn extend<I: IntoIterator<Item = TokenTree>>(&mut self, iter: I) {
        for t in iter {
            self.trees.push(t);
        }
    }
}

impl Extend<TokenStream> for TokenStream {
    fn extend<I: IntoIterator<Item = TokenStream>>(&mut self, iter: I) {
        for mut s in iter {
            for t in core::mem::replace(&mut s.trees, Vec::new()) {
                self.trees.push(t);
            }
        }
    }
}

impl FromIterator<TokenTree> for TokenStream {
    fn from_iter<I: IntoIterator<Item = TokenTree>>(iter: I) -> TokenStream {
        let mut s = TokenStream::new();
        for t in iter {
            s.trees.push(t);
        }
        s
    }
}

impl FromIterator<TokenStream> for TokenStream {
    fn from_iter<I: IntoIterator<Item = TokenStream>>(iter: I) -> TokenStream {
        let mut s = TokenStream::new();
        for mut x in iter {
            for t in core::mem::replace(&mut x.trees, Vec::new()) {
                s.trees.push(t);
            }
        }
        s
    }
}

// ---------------------------------------------------------------- printing (rustc's rules)

fn is_reserved(s: &str) -> bool {
    match s {
        "as" | "break" | "const" | "continue" | "crate" | "else" | "enum" | "extern" | "false"
        | "fn" | "for" | "if" | "impl" | "in" | "let" | "loop" | "match" | "mod" | "move"
        | "mut" | "pub" | "ref" | "return" | "self" | "Self" | "static" | "struct" | "super"
        | "trait" | "true" | "type" | "unsafe" | "use" | "where" | "while" | "async" | "await"
        | "dyn" | "abstract" | "become" | "box" | "do" | "final" | "macro" | "override"
        | "priv" | "typeof" | "unsized" | "virtual" | "yield" | "try" | "_" => true,
        _ => false,
    }
}

fn space_between(a: &TokenTree, b: &TokenTree) -> bool {
    let b_punct = matches!(b, TokenTree::Punct(_));
    let a_punct = matches!(a, TokenTree::Punct(_));
    if let TokenTree::Punct(p) = a {
        if p.ch == '.' && !b_punct {
            return false;
        }
        if p.ch == '$' {
            if let TokenTree::Ident(_) = b {
                return false;
            }
        }
        if p.ch == '#' {
            if let TokenTree::Group(g) = b {
                if g.delim == Delimiter::Bracket {
                    return false;
                }
            }
        }
    }
    if let TokenTree::Punct(p) = b {
        if (p.ch == ',' || p.ch == ';' || p.ch == '.') && !a_punct {
            return false;
        }
    }
    if let TokenTree::Ident(i) = a {
        if let TokenTree::Group(g) = b {
            if g.delim == Delimiter::Parenthesis
                && (i.raw
                    || !is_reserved(&i.name)
                    || i.name == "fn"
                    || i.name == "Self"
                    || i.name == "pub")
            {
                return false;
            }
        }
    }
    true
}

fn print_trees(trees: &[TokenTree], s: &mut String) {
    let mut i = 0;
    while i < trees.len() {
        let t = &trees[i];
        match t {
            TokenTree::Group(g) => print_group(g, s),
            TokenTree::Ident(x) => s.push_str(&x.to_string()),
            TokenTree::Punct(p) => s.push(p.ch),
            TokenTree::Literal(l) => s.push_str(&l.text),
        }
        if i + 1 < trees.len() {
            let joint = match t {
                TokenTree::Punct(p) => p.spacing == Spacing::Joint,
                _ => false,
            };
            if !joint && space_between(t, &trees[i + 1]) {
                s.push(' ');
            }
        }
        i += 1;
    }
}

fn print_group(g: &Group, s: &mut String) {
    let (o, c) = match g.delim {
        Delimiter::Parenthesis => ("(", ")"),
        Delimiter::Brace => ("{", "}"),
        Delimiter::Bracket => ("[", "]"),
        Delimiter::None => ("", ""),
    };
    s.push_str(o);
    if g.delim == Delimiter::Brace && !g.stream.trees.is_empty() {
        s.push(' ');
        print_trees(&g.stream.trees, s);
        s.push(' ');
    } else {
        print_trees(&g.stream.trees, s);
    }
    s.push_str(c);
}

/// `"1u8".parse::<Literal>()`: one literal token (a leading `-` belongs to it, as rustc).
impl core::str::FromStr for Literal {
    type Err = LexError;
    fn from_str(s: &str) -> Result<Literal, LexError> {
        let ts = __eko::parse(s).ok_or(LexError { _p: () })?;
        let mut it = ts.into_iter();
        match (it.next(), it.next(), it.next()) {
            (Some(TokenTree::Literal(l)), None, _) => Ok(l),
            (Some(TokenTree::Punct(p)), Some(TokenTree::Literal(l)), None) if p.as_char() == '-' => {
                let mut t = String::from("-");
                t.push_str(&l.text);
                Ok(Literal::from_text(t))
            }
            _ => Err(LexError { _p: () }),
        }
    }
}

impl PartialEq<char> for Punct {
    fn eq(&self, other: &char) -> bool {
        self.ch == *other
    }
}

impl PartialEq<Punct> for char {
    fn eq(&self, other: &Punct) -> bool {
        *self == other.ch
    }
}

/// `"..".parse::<TokenStream>()` failed: the text does not lex (rustc's `proc_macro::LexError`).
#[derive(Debug, Clone)]
pub struct LexError {
    _p: (),
}

impl core::fmt::Display for LexError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("cannot parse string into token stream")
    }
}

impl core::error::Error for LexError {}

/// Error returned by `TokenStream::expand_expr` when macro expansion fails or is unavailable.
#[derive(Debug, Clone)]
pub struct ExpandError {
    _p: (),
}

impl core::fmt::Display for ExpandError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("macro expansion ignored token stream")
    }
}

impl core::error::Error for ExpandError {}

/// Tracked file dependency notifications (`proc_macro::tracked_path`).
pub mod tracked_path {
    pub fn path<P: core::convert::AsRef<str>>(_path: P) {}
}

/// As rustc: lexed into token trees, every span the call site's. The compiler's lexer does the
/// lexing (`__eko::parse`), so the tokens are exactly the ones the compiler reads back.
impl core::str::FromStr for TokenStream {
    type Err = LexError;
    fn from_str(s: &str) -> Result<TokenStream, LexError> {
        __eko::parse(s).ok_or(LexError { _p: () })
    }
}

impl core::fmt::Display for TokenStream {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_string())
    }
}
impl core::fmt::Display for TokenTree {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_string())
    }
}
impl core::fmt::Display for Group {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_string())
    }
}
impl core::fmt::Display for Ident {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_string())
    }
}
impl core::fmt::Display for Punct {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_string())
    }
}
impl core::fmt::Display for Literal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.text)
    }
}

/// The server side of EKO's out-of-process proc-macro bridge. Not part of rustc's proc_macro API.
///
/// ekod links a proc-macro crate with this library into a server program per proc-macro unit and
/// talks to it over a pipe pair (the server's fds 0 and 1). The wire is framed-v1: u32 big-endian
/// payload length, one kind byte (0 Text, 1 Binary), the payload. A Text frame is one request or
/// reply line of space-separated words; a Binary frame is a span then a token stream in the
/// encoding of the compiler's twin token model (frontend-relax relax-base/src/pm.rs):
///   span = 7 x u32 LE (lo, hi, start line, start column, end line, end column, file);
///   stream = u32 LE count + trees; tree = u8 tag (0 group, 1 ident, 2 punct, 3 literal) + span +
///   group: u8 delimiter (0 paren, 1 brace, 2 bracket, 3 none) + stream | ident: u8 raw + text |
///   punct: u32 char + u8 spacing (0 joint, 1 alone) | literal: text; text = u32 LE length + bytes.
///
/// Requests (compiler to server):
///   `list`                 reply Text `ok` then one Text `<index> <kind> <name> [helper..]` per entry
///                          (kind: bang, attr, derive) and a Text `end`.
///   `env`                  followed by one Binary: u32 LE pair count, then each key and value
///                          as u32 LE byte length + raw bytes. Replaces all overrides; replies `ok`.
///                          An empty table restores the base environment. Values (including
///                          CARGO_MANIFEST_DIR) remain active until the next `env` or `exit`.
///   `call <index>`         followed by one Binary (call-site span + input) for bang and derive
///                          entries, two for attr entries (call-site span + attribute arguments, then
///                          span + item). While the macro runs, the server may send Text `parse` and a
///                          Binary of UTF-8 source (`str::parse::<TokenStream>`); the compiler lexes it
///                          and answers Text `ok` + Binary (span + stream) or Text `err`. The call ends
///                          with Text `ok` + Binary (span + output stream) or Text `err <message>`.
///   `exit`                 the server exits with status 0.
pub mod __eko {
    use super::*;
    use core::cell::Cell;

    /// framed-v1 frame kinds (0 Text, 1 Binary).
    pub const KIND_TEXT: u8 = 0;
    pub const KIND_BINARY: u8 = 1;
    /// framed-v1 frame payload limit.
    pub const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

    /// A macro function of the proc-macro crate, by the attribute that declared it.
    #[derive(Clone, Copy)]
    pub enum Macro {
        /// `#[proc_macro]`
        Bang(fn(TokenStream) -> TokenStream),
        /// `#[proc_macro_attribute]`: (attribute arguments, item)
        Attr(fn(TokenStream, TokenStream) -> TokenStream),
        /// `#[proc_macro_derive(Name, attributes(..))]`
        Derive(fn(TokenStream) -> TokenStream),
    }

    /// One exported macro: the table the compiler generates for a proc-macro crate.
    #[derive(Clone, Copy)]
    pub struct Entry {
        pub name: &'static str,
        pub helpers: &'static [&'static str],
        pub run: Macro,
    }

    impl Entry {
        pub const fn bang(name: &'static str, f: fn(TokenStream) -> TokenStream) -> Entry {
            Entry { name, helpers: &[], run: Macro::Bang(f) }
        }
        pub const fn attr(
            name: &'static str,
            f: fn(TokenStream, TokenStream) -> TokenStream,
        ) -> Entry {
            Entry { name, helpers: &[], run: Macro::Attr(f) }
        }
        pub const fn derive(
            name: &'static str,
            helpers: &'static [&'static str],
            f: fn(TokenStream) -> TokenStream,
        ) -> Entry {
            Entry { name, helpers, run: Macro::Derive(f) }
        }
        fn kind(&self) -> &'static str {
            match self.run {
                Macro::Bang(_) => "bang",
                Macro::Attr(_) => "attr",
                Macro::Derive(_) => "derive",
            }
        }
    }

    /// Why the wire stopped.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum WireError {
        /// The peer closed the pipe.
        Closed,
        /// A read or write failed (the call's return value).
        Io(isize),
        /// A frame is malformed, too large or not the one the protocol expects here.
        Protocol(&'static str),
    }

    /// One framed-v1 endpoint.
    pub trait Wire {
        fn send(&mut self, kind: u8, payload: &[u8]) -> Result<(), WireError>;
        fn recv(&mut self) -> Result<(u8, Vec<u8>), WireError>;
    }

    /// framed-v1 encoding of one frame.
    pub fn encode_frame(kind: u8, payload: &[u8], out: &mut Vec<u8>) -> Result<(), WireError> {
        if payload.len() > MAX_FRAME_BYTES {
            return Err(WireError::Protocol("frame payload exceeds the framed-v1 limit"));
        }
        out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        out.push(kind);
        out.extend_from_slice(payload);
        Ok(())
    }

    /// The server's own fds: requests on `input`, replies on `output`.
    pub struct FdWire {
        input: i32,
        output: i32,
    }

    unsafe extern "C" {
        fn read(fd: i32, buf: *mut u8, count: usize) -> isize;
        fn write(fd: i32, buf: *const u8, count: usize) -> isize;
        fn dup(fd: i32) -> i32;
        fn dup2(src: i32, dst: i32) -> i32;
        fn close(fd: i32) -> i32;
    }

    impl FdWire {
        pub fn new(input: i32, output: i32) -> FdWire {
            FdWire { input, output }
        }
        fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), WireError> {
            let mut done = 0;
            while done < buf.len() {
                // SAFETY: the pointer and length name the unread tail of `buf`.
                let n = unsafe { read(self.input, buf[done..].as_mut_ptr(), buf.len() - done) };
                if n == 0 {
                    return Err(WireError::Closed);
                }
                if n < 0 {
                    return Err(WireError::Io(n));
                }
                done += n as usize;
            }
            Ok(())
        }
    }

    impl Wire for FdWire {
        fn send(&mut self, kind: u8, payload: &[u8]) -> Result<(), WireError> {
            let mut frame = Vec::with_capacity(payload.len() + 5);
            encode_frame(kind, payload, &mut frame)?;
            let mut done = 0;
            while done < frame.len() {
                // SAFETY: the pointer and length name the unwritten tail of `frame`.
                let n = unsafe { write(self.output, frame[done..].as_ptr(), frame.len() - done) };
                if n <= 0 {
                    return Err(if n == 0 { WireError::Closed } else { WireError::Io(n) });
                }
                done += n as usize;
            }
            Ok(())
        }
        fn recv(&mut self) -> Result<(u8, Vec<u8>), WireError> {
            let mut head = [0u8; 5];
            self.read_exact(&mut head)?;
            let len = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
            if len > MAX_FRAME_BYTES {
                return Err(WireError::Protocol("frame payload exceeds the framed-v1 limit"));
            }
            let mut payload = alloc::vec![0u8; len];
            self.read_exact(&mut payload)?;
            Ok((head[4], payload))
        }
    }

    /// The call in progress: the server runs one macro call at a time on its one thread.
    struct CallState {
        call_site: Cell<Span>,
        in_macro: Cell<bool>,
        /// The wire of the running call (`str::parse` asks the compiler to lex); None outside one.
        wire: Cell<Option<*mut dyn Wire>>,
    }

    // SAFETY: one thread (the server's) ever touches the state; see CallState.
    unsafe impl Sync for CallState {}

    const DEFAULT_SPAN: Span = Span { lo: 0, hi: 0, sl: 1, sc: 1, el: 1, ec: 1, file: 0 };

    static STATE: CallState = CallState {
        call_site: Cell::new(DEFAULT_SPAN),
        in_macro: Cell::new(false),
        wire: Cell::new(None),
    };

    struct CallGuard;

    impl Drop for CallGuard {
        fn drop(&mut self) {
            STATE.wire.set(None);
            STATE.in_macro.set(false);
            STATE.call_site.set(DEFAULT_SPAN);
        }
    }

    pub(crate) fn call_site() -> Span {
        STATE.call_site.get()
    }

    pub(crate) fn in_macro() -> bool {
        STATE.in_macro.get()
    }

    /// `src` lexed by the compiler into a stream with call-site spans; None when it does not lex
    /// or when no call is running (there is no compiler to ask).
    pub(crate) fn parse(src: &str) -> Option<TokenStream> {
        let wire = STATE.wire.get()?;
        // SAFETY: `wire` is the `&mut dyn Wire` `call` holds for the duration of the macro call on
        // this thread; the macro runs inside that borrow and nothing else uses it meanwhile.
        let wire = unsafe { &mut *wire };
        wire.send(KIND_TEXT, b"parse").ok()?;
        wire.send(KIND_BINARY, src.as_bytes()).ok()?;
        match wire.recv().ok()? {
            (KIND_TEXT, line) if line == b"ok" => {}
            _ => return None,
        }
        let (kind, body) = wire.recv().ok()?;
        if kind != KIND_BINARY {
            return None;
        }
        let mut r = Reader { b: &body, i: 0 };
        r.span()?;
        let mut ts = r.stream()?;
        respan(&mut ts.trees, call_site());
        Some(ts)
    }

    fn respan(trees: &mut Vec<TokenTree>, sp: Span) {
        for t in trees.iter_mut() {
            match t {
                TokenTree::Group(g) => {
                    g.span = sp;
                    respan(&mut g.stream.trees, sp);
                }
                TokenTree::Ident(x) => x.span = sp,
                TokenTree::Punct(p) => p.span = sp,
                TokenTree::Literal(l) => l.span = sp,
            }
        }
    }

    fn expect_binary(wire: &mut dyn Wire) -> Result<(Span, TokenStream), WireError> {
        let (kind, body) = wire.recv()?;
        if kind != KIND_BINARY {
            return Err(WireError::Protocol("expected a Binary frame of span and stream"));
        }
        let mut r = Reader { b: &body, i: 0 };
        let span = r.span().ok_or(WireError::Protocol("truncated span"))?;
        let stream = r.stream().ok_or(WireError::Protocol("truncated token stream"))?;
        if r.i != body.len() {
            return Err(WireError::Protocol("bytes after the token stream"));
        }
        Ok((span, stream))
    }

    /// Runs one `call` request: reads its inputs, runs the macro, sends the reply.
    /// Guards restore the call state on return or unwind. In panic=abort builds, a panic
    /// terminates the server process instead.
    fn call(wire: &mut (dyn Wire + 'static), entry: &Entry) -> Result<(), WireError> {
        let (call, first) = expect_binary(wire)?;
        let item = match entry.run {
            Macro::Attr(_) => Some(expect_binary(wire)?.1),
            Macro::Bang(_) | Macro::Derive(_) => None,
        };
        let _env = eko::env::scoped_overrides();
        let guard = CallGuard;
        STATE.call_site.set(call);
        STATE.in_macro.set(true);
        let running: *mut dyn Wire = &mut *wire;
        STATE.wire.set(Some(running));
        let out = match (entry.run, item) {
            (Macro::Attr(f), Some(item)) => f(first, item),
            (Macro::Bang(f), _) | (Macro::Derive(f), _) => f(first),
            (Macro::Attr(_), None) => unreachable!("attr entries read their item above"),
        };
        drop(guard);
        let mut body = Vec::new();
        wspan(&mut body, &call);
        write_stream(&mut body, &out.trees);
        wire.send(KIND_TEXT, b"ok")?;
        wire.send(KIND_BINARY, &body)
    }

    fn decode_env(body: &[u8]) -> Option<eko::env::Overrides> {
        let mut r = Reader { b: body, i: 0 };
        let count = r.u32()? as usize;
        if count > body.len().saturating_sub(r.i) / 8 {
            return None;
        }
        let mut overrides = eko::env::Overrides::new();
        for _ in 0..count {
            let key = r.bytes()?;
            let value = r.bytes()?;
            if key.is_empty() || key.contains(&0) || key.contains(&b'=') || value.contains(&0) {
                return None;
            }
            overrides.insert(key.to_vec(), Some(value.to_vec()));
        }
        if r.i != body.len() {
            return None;
        }
        Some(overrides)
    }

    /// Serves requests on `wire` until `exit` (Ok) or a wire failure.
    pub fn serve_on(wire: &mut (dyn Wire + 'static), entries: &[Entry]) -> Result<(), WireError> {
        let _env = eko::env::scoped_overrides();
        loop {
            let (kind, line) = wire.recv()?;
            if kind != KIND_TEXT {
                return Err(WireError::Protocol("expected a Text request line"));
            }
            let line = core::str::from_utf8(&line)
                .map_err(|_| WireError::Protocol("request line is not UTF-8"))?;
            let mut words = line.split(' ');
            match (words.next(), words.next(), words.next()) {
                (Some("exit"), None, _) => return Ok(()),
                (Some("list"), None, _) => {
                    wire.send(KIND_TEXT, b"ok")?;
                    for (index, entry) in entries.iter().enumerate() {
                        let mut row = String::new();
                        push_u64(&mut row, index as u64);
                        row.push(' ');
                        row.push_str(entry.kind());
                        row.push(' ');
                        row.push_str(entry.name);
                        for helper in entry.helpers {
                            row.push(' ');
                            row.push_str(helper);
                        }
                        wire.send(KIND_TEXT, row.as_bytes())?;
                    }
                    wire.send(KIND_TEXT, b"end")?;
                }
                (Some("env"), None, _) => {
                    let (kind, body) = wire.recv()?;
                    if kind != KIND_BINARY {
                        return Err(WireError::Protocol("expected Binary environment frame"));
                    }
                    let overrides = decode_env(&body)
                        .ok_or(WireError::Protocol("invalid environment frame"))?;
                    eko::env::replace_overrides(overrides);
                    wire.send(KIND_TEXT, b"ok")?;
                }
                (Some("call"), Some(index), None) => {
                    let entry = index.parse::<usize>().ok().and_then(|i| entries.get(i));
                    match entry {
                        Some(entry) => call(wire, entry)?,
                        None => {
                            let mut reply = String::from("err no macro entry ");
                            reply.push_str(index);
                            wire.send(KIND_TEXT, reply.as_bytes())?;
                        }
                    }
                }
                _ => return Err(WireError::Protocol("unknown request")),
            }
        }
    }

    /// The server program's body: serves fds 0 and 1; the exit status for the compiler
    /// (0 after `exit`, 1 when the pipe closed early, 2 on a malformed or failed wire).
    ///
    /// Duplicates fd 1 onto a private descriptor for the framed-v1 wire and redirects fd 1
    /// to fd 2 (stderr) so any `println!` inside a user proc-macro never corrupts the wire.
    pub fn serve(entries: &[Entry]) -> i32 {
        let wire_out = unsafe { dup(1) };
        let out_fd = if wire_out >= 0 {
            unsafe {
                let _ = dup2(2, 1);
            }
            wire_out
        } else {
            1
        };
        let mut wire = FdWire::new(0, out_fd);
        let rc = match serve_on(&mut wire, entries) {
            Ok(()) => 0,
            Err(WireError::Closed) => 1,
            Err(_) => 2,
        };
        if wire_out >= 0 {
            unsafe {
                let _ = close(wire_out);
            }
        }
        rc
    }

    /// The compiler's half of the encoding, for programs that speak to a server.
    pub fn encode(span: Span, stream: &TokenStream, out: &mut Vec<u8>) {
        wspan(out, &span);
        write_stream(out, &stream.trees);
    }

    /// Decodes a Binary payload of span + stream; None when it is truncated or has trailing bytes.
    pub fn decode(bytes: &[u8]) -> Option<(Span, TokenStream)> {
        let mut r = Reader { b: bytes, i: 0 };
        let span = r.span()?;
        let stream = r.stream()?;
        if r.i != bytes.len() {
            return None;
        }
        Some((span, stream))
    }

    struct Reader<'a> {
        b: &'a [u8],
        i: usize,
    }

    impl<'a> Reader<'a> {
        fn u8(&mut self) -> Option<u8> {
            let v = *self.b.get(self.i)?;
            self.i += 1;
            Some(v)
        }
        fn u32(&mut self) -> Option<u32> {
            let b = self.b.get(self.i..self.i + 4)?;
            self.i += 4;
            Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        }
        fn span(&mut self) -> Option<Span> {
            Some(Span {
                lo: self.u32()?,
                hi: self.u32()?,
                sl: self.u32()?,
                sc: self.u32()?,
                el: self.u32()?,
                ec: self.u32()?,
                file: self.u32()?,
            })
        }
        fn bytes(&mut self) -> Option<&'a [u8]> {
            let n = self.u32()? as usize;
            let end = self.i.checked_add(n)?;
            let bytes = self.b.get(self.i..end)?;
            self.i = end;
            Some(bytes)
        }
        fn text(&mut self) -> Option<String> {
            String::from_utf8(self.bytes()?.to_vec()).ok()
        }
        fn stream(&mut self) -> Option<TokenStream> {
            let n = self.u32()? as usize;
            // Every tree has at least tag (1) + span (28) + payload (>= 4) = 33 bytes.
            if n > self.b.len().saturating_sub(self.i) / 30 {
                return None;
            }
            let mut trees = Vec::with_capacity(n);
            for _ in 0..n {
                let tag = self.u8()?;
                let span = self.span()?;
                trees.push(match tag {
                    0 => {
                        let delim = match self.u8()? {
                            0 => Delimiter::Parenthesis,
                            1 => Delimiter::Brace,
                            2 => Delimiter::Bracket,
                            3 => Delimiter::None,
                            _ => return None,
                        };
                        let stream = self.stream()?;
                        TokenTree::Group(Group { delim, stream, span })
                    }
                    1 => {
                        let raw = match self.u8()? {
                            0 => false,
                            1 => true,
                            _ => return None,
                        };
                        let name = self.text()?;
                        TokenTree::Ident(Ident { name, raw, span })
                    }
                    2 => {
                        let ch = char::from_u32(self.u32()?)?;
                        let spacing = match self.u8()? {
                            0 => Spacing::Joint,
                            1 => Spacing::Alone,
                            _ => return None,
                        };
                        TokenTree::Punct(Punct { ch, spacing, span })
                    }
                    3 => TokenTree::Literal(Literal { text: self.text()?, span }),
                    _ => return None,
                });
            }
            Some(TokenStream { trees })
        }
    }

    fn w32(w: &mut Vec<u8>, v: u32) {
        w.extend_from_slice(&v.to_le_bytes());
    }

    fn wspan(w: &mut Vec<u8>, s: &Span) {
        for v in [s.lo, s.hi, s.sl, s.sc, s.el, s.ec, s.file] {
            w32(w, v);
        }
    }

    fn wtext(w: &mut Vec<u8>, s: &str) {
        w32(w, s.len() as u32);
        w.extend_from_slice(s.as_bytes());
    }

    fn write_stream(w: &mut Vec<u8>, trees: &[TokenTree]) {
        w32(w, trees.len() as u32);
        for t in trees {
            match t {
                TokenTree::Group(g) => {
                    w.push(0);
                    wspan(w, &g.span);
                    w.push(match g.delim {
                        Delimiter::Parenthesis => 0,
                        Delimiter::Brace => 1,
                        Delimiter::Bracket => 2,
                        Delimiter::None => 3,
                    });
                    write_stream(w, &g.stream.trees);
                }
                TokenTree::Ident(x) => {
                    w.push(1);
                    wspan(w, &x.span);
                    w.push(x.raw as u8);
                    wtext(w, &x.name);
                }
                TokenTree::Punct(p) => {
                    w.push(2);
                    wspan(w, &p.span);
                    w32(w, p.ch as u32);
                    w.push(if p.spacing == Spacing::Joint { 0 } else { 1 });
                }
                TokenTree::Literal(l) => {
                    w.push(3);
                    wspan(w, &l.span);
                    wtext(w, &l.text);
                }
            }
        }
    }
}
