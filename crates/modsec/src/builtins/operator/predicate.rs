//! Byte-oriented implementations of scalar and simple string predicates.
//!

use std::fmt;

/// A parameter error found while compiling a predicate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PredicateError {
    /// Human-readable diagnostic.
    pub message: String,
}

impl fmt::Display for PredicateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PredicateError {}

/// Match result, including the byte span suitable for a rule's capture state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Match {
    /// Whether this predicate matched.
    pub matched: bool,
    /// Byte offset of the relevant input span, if any.
    pub offset: Option<usize>,
    /// Byte length of the relevant input span, if any.
    pub length: Option<usize>,
}

impl Match {
    const fn yes() -> Self {
        Self {
            matched: true,
            offset: None,
            length: None,
        }
    }
    const fn no() -> Self {
        Self {
            matched: false,
            offset: None,
            length: None,
        }
    }
    const fn span(offset: usize, length: usize) -> Self {
        Self {
            matched: true,
            offset: Some(offset),
            length: Some(length),
        }
    }
}

/// Supported predicates. Numeric arguments are compiled as signed decimal integers;
/// malformed numeric inputs follow ModSecurity's `atoi` behavior and become zero.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Predicate {
    Eq(i64),
    Gt(i64),
    Ge(i64),
    Lt(i64),
    Le(i64),
    Contains(Vec<u8>),
    BeginsWith(Vec<u8>),
    EndsWith(Vec<u8>),
    ContainsWord(Vec<u8>),
    Within(Vec<u8>),
    StrMatch(Vec<u8>),
    StrEq(Vec<u8>),
    ValidateByteRange(Box<[bool; 256]>),
    ValidateUrlEncoding,
    ValidateUtf8Encoding,
    UnconditionalMatch,
    NoMatch,
}

fn atoi(bytes: &[u8]) -> i64 {
    let s = String::from_utf8_lossy(bytes);
    let s = s.trim_start();
    let end = s
        .find(|c: char| !(c.is_ascii_digit() || c == '+' || c == '-'))
        .unwrap_or(s.len());
    let token = &s[..end];
    // strtoll accepts only one sign and a digit sequence.
    let digits = token.strip_prefix(['+', '-']).unwrap_or(token);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        0
    } else {
        token.parse().unwrap_or(if token.starts_with('-') {
            i64::MIN
        } else {
            i64::MAX
        })
    }
}

/// Parse a named operator and its literal parameter. Returns `None` for unowned names.
pub fn parse(name: &[u8], parameter: &[u8]) -> Result<Option<Predicate>, PredicateError> {
    let n = name.iter().map(u8::to_ascii_lowercase).collect::<Vec<_>>();
    let p = parameter.to_vec();
    let pred = match n.as_slice() {
        b"eq" => Some(Predicate::Eq(atoi(parameter))),
        b"gt" => Some(Predicate::Gt(atoi(parameter))),
        b"ge" => Some(Predicate::Ge(atoi(parameter))),
        b"lt" => Some(Predicate::Lt(atoi(parameter))),
        b"le" => Some(Predicate::Le(atoi(parameter))),
        b"contains" => Some(Predicate::Contains(p)),
        b"beginswith" => Some(Predicate::BeginsWith(p)),
        b"endswith" => Some(Predicate::EndsWith(p)),
        b"containsword" => Some(Predicate::ContainsWord(p)),
        b"within" => Some(Predicate::Within(p)),
        b"strmatch" => Some(Predicate::StrMatch(p)),
        b"streq" => Some(Predicate::StrEq(p)),
        b"validatebyterange" => {
            let mut set = [false; 256];
            for item in parameter.split(|b| *b == b',') {
                let mut it = item.split(|b| *b == b'-');
                let a = byte_number(it.next().unwrap_or_default())?;
                let z = match it.next() {
                    Some(v) => byte_number(v)?,
                    None => a,
                };
                if it.next().is_some() || a > z {
                    return Err(err("invalid byte range"));
                }
                for slot in &mut set[a..=z] {
                    *slot = true;
                }
            }
            Some(Predicate::ValidateByteRange(Box::new(set)))
        }
        b"validateurlencoding" => Some(Predicate::ValidateUrlEncoding),
        b"validateutf8encoding" => Some(Predicate::ValidateUtf8Encoding),
        b"unconditionalmatch" => Some(Predicate::UnconditionalMatch),
        b"nomatch" => Some(Predicate::NoMatch),
        _ => None,
    };
    Ok(pred)
}
fn err(s: &str) -> PredicateError {
    PredicateError { message: s.into() }
}
fn byte_number(b: &[u8]) -> Result<usize, PredicateError> {
    let s = std::str::from_utf8(b).map_err(|_| err("byte range is not ASCII"))?;
    let n = s.parse::<usize>().map_err(|_| err("invalid byte value"))?;
    if n > 255 {
        Err(err("byte value exceeds 255"))
    } else {
        Ok(n)
    }
}

/// Evaluate a predicate against raw input. Offsets and lengths are byte-based.
pub fn evaluate(predicate: &Predicate, input: &[u8]) -> Match {
    match predicate {
        Predicate::Eq(n) => {
            if atoi(input) == *n {
                Match::yes()
            } else {
                Match::no()
            }
        }
        Predicate::Gt(n) => {
            if atoi(input) > *n {
                Match::yes()
            } else {
                Match::no()
            }
        }
        Predicate::Ge(n) => {
            if atoi(input) >= *n {
                Match::yes()
            } else {
                Match::no()
            }
        }
        Predicate::Lt(n) => {
            if atoi(input) < *n {
                Match::yes()
            } else {
                Match::no()
            }
        }
        Predicate::Le(n) => {
            if atoi(input) <= *n {
                Match::yes()
            } else {
                Match::no()
            }
        }
        Predicate::Contains(p) | Predicate::StrMatch(p) => input
            .windows(p.len().max(1))
            .position(|w| if p.is_empty() { false } else { w == p })
            .map_or_else(Match::no, |i| Match::span(i, p.len())),
        Predicate::BeginsWith(p) => {
            if input.starts_with(p) {
                Match::span(0, p.len())
            } else {
                Match::no()
            }
        }
        Predicate::EndsWith(p) => {
            if input.ends_with(p) {
                Match::span(input.len() - p.len(), p.len())
            } else {
                Match::no()
            }
        }
        Predicate::StrEq(p) => {
            if input == p {
                Match::yes()
            } else {
                Match::no()
            }
        }
        Predicate::ContainsWord(p) => {
            if p.is_empty() {
                return Match::yes();
            }
            input
                .windows(p.len())
                .enumerate()
                .find(|(i, w)| {
                    *w == p
                        && (*i == 0 || !ascii_word(input[*i - 1]))
                        && (*i + p.len() == input.len() || !ascii_word(input[*i + p.len()]))
                })
                .map_or_else(Match::no, |(i, _)| Match::span(i, p.len()))
        }
        Predicate::Within(p) => {
            if input.is_empty() {
                Match::yes()
            } else {
                p.windows(input.len())
                    .position(|w| w == input)
                    .map_or_else(Match::no, |i| Match::span(i, input.len()))
            }
        }
        Predicate::ValidateByteRange(set) => {
            let bad = input.iter().position(|b| !set[*b as usize]);
            bad.map_or_else(Match::no, |i| Match::span(i, input.len()))
        }
        Predicate::ValidateUrlEncoding => {
            if input.is_empty() {
                return Match::no();
            }
            let mut i = 0;
            while i < input.len() {
                if input[i] == b'%' {
                    if i + 2 >= input.len()
                        || !input[i + 1].is_ascii_hexdigit()
                        || !input[i + 2].is_ascii_hexdigit()
                    {
                        return Match::span(i, input.len());
                    }
                    i += 3
                } else {
                    i += 1
                }
            }
            Match::no()
        }
        Predicate::ValidateUtf8Encoding => {
            if std::str::from_utf8(input).is_ok() {
                Match::no()
            } else {
                let e = std::str::from_utf8(input).err();
                let i = e.map_or(0, |e| e.valid_up_to());
                Match::span(i, input.len())
            }
        }
        Predicate::UnconditionalMatch => Match::yes(),
        Predicate::NoMatch => Match::no(),
    }
}
fn ascii_word(b: u8) -> bool {
    b.is_ascii_alphabetic()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parsed(n: &[u8], p: &[u8]) -> Predicate {
        parse(n, p).ok().flatten().unwrap_or(Predicate::NoMatch)
    }
    #[test]
    fn byte_matching_offsets_and_embedded_nul() {
        assert_eq!(
            evaluate(&parsed(b"contains", b"\0x"), b"a\0xb"),
            Match::span(1, 2)
        );
        assert_eq!(
            evaluate(&parsed(b"within", b"abcde"), b"cd"),
            Match::span(2, 2)
        );
    }
    #[test]
    fn contains_word_uses_ascii_boundaries() {
        assert_eq!(
            evaluate(&parsed(b"containsWord", b"cat"), b"a cat!"),
            Match::span(2, 3)
        );
        assert!(!evaluate(&parsed(b"containsWord", b"cat"), b"scatter").matched);
    }
    #[test]
    fn validators_report_first_bad_byte() {
        assert_eq!(
            evaluate(&parsed(b"validateUrlEncoding", b""), b"%Q0"),
            Match::span(0, 3)
        );
        assert_eq!(
            evaluate(&parsed(b"validateUtf8Encoding", b""), b"ok\xff"),
            Match::span(2, 3)
        );
        assert_eq!(
            evaluate(&parsed(b"validateByteRange", b"0-127"), b"x\xff"),
            Match::span(1, 2)
        );
    }
    #[test]
    fn byte_range_rejects_invalid_parameter() {
        assert!(parse(b"validateByteRange", b"2-1").is_err());
    }
}
