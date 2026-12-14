//! Borrowed byte-oriented parsing for request `Cookie` header fields.
//!
//! This component exposes parsed cookie pairs without changing headers or
//! copying their bytes. The engine's request-cookie selectors use this view.
//!
//! ```
//! use modsec::{Cookie, CookieHeaders, Header};
//! let headers = [Header { name: b"Cookie", value: b"a=1; b=two" }];
//! let cookies = CookieHeaders::new(&headers);
//! assert_eq!(cookies.find(b"b").next(), Some(Cookie { name: b"b", value: b"two" }));
//! // The lookup key only needs to live while its iterator is used.
//! {
//!     let local_name = String::from("a");
//!     assert_eq!(cookies.find(local_name.as_bytes()).next().unwrap().value, b"1");
//! }
//! ```

use crate::Header;

/// One borrowed name/value pair from a Cookie header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cookie<'a> {
    /// Cookie name bytes, excluding surrounding whitespace.
    pub name: &'a [u8],
    /// Cookie value bytes, excluding surrounding whitespace and quotes.
    pub value: &'a [u8],
}

/// Ordered view over cookie pairs in all case-insensitive `Cookie` headers.
#[derive(Debug, Clone, Copy)]
pub struct CookieHeaders<'a> {
    headers: &'a [Header<'a>],
}

impl<'a> CookieHeaders<'a> {
    /// Create a zero-copy cookie view over caller-owned ordered headers.
    pub fn new(headers: &'a [Header<'a>]) -> Self {
        Self { headers }
    }

    /// Iterate all valid cookie pairs, preserving header and field order.
    pub fn iter(&self) -> CookieIter<'a> {
        CookieIter {
            headers: self.headers,
            header: 0,
            rest: &[],
        }
    }

    /// Iterate valid pairs whose names exactly match `name` (case-sensitive).
    pub fn find<'b>(&'b self, name: &'b [u8]) -> impl Iterator<Item = Cookie<'a>> + 'b {
        self.iter().filter(move |cookie| cookie.name == name)
    }
}

/// Iterator over borrowed cookie pairs.
pub struct CookieIter<'a> {
    headers: &'a [Header<'a>],
    header: usize,
    rest: &'a [u8],
}

impl<'a> Iterator for CookieIter<'a> {
    type Item = Cookie<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.rest.is_empty() {
                let header = self.headers.get(self.header)?;
                self.header += 1;
                if !header.name.eq_ignore_ascii_case(b"cookie") {
                    continue;
                }
                self.rest = header.value;
            }
            let (part, remaining) = match self.rest.iter().position(|b| *b == b';') {
                Some(i) => (&self.rest[..i], &self.rest[i + 1..]),
                None => (self.rest, &[][..]),
            };
            self.rest = remaining;
            let part = trim(part);
            let Some(eq) = part.iter().position(|b| *b == b'=') else {
                continue;
            };
            let name = trim(&part[..eq]);
            let mut value = trim(&part[eq + 1..]);
            if name.is_empty() {
                continue;
            }
            if value.len() >= 2 && value.first() == Some(&b'"') && value.last() == Some(&b'"') {
                value = &value[1..value.len() - 1];
            }
            return Some(Cookie { name, value });
        }
    }
}

fn trim(mut bytes: &[u8]) -> &[u8] {
    while bytes.first().is_some_and(u8::is_ascii_whitespace) {
        bytes = &bytes[1..];
    }
    while bytes.last().is_some_and(u8::is_ascii_whitespace) {
        bytes = &bytes[..bytes.len() - 1];
    }
    bytes
}
