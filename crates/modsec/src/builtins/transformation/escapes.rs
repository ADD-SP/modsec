//! Escape, entity, and Unicode transformations.
//!
//! These routines operate on bytes so malformed input can be handled without
//! requiring the input to be UTF-8. Invalid or incomplete escape sequences are
//! retained literally unless a decoder explicitly documents otherwise.

/// Decodes URL escapes, plus selected non-ASCII octets through an optional map.
///
/// Percent escapes are decoded once. Invalid percent sequences are retained.
/// A mapped byte is interpreted through the supplied 256-entry Unicode map;
/// unmapped bytes are copied unchanged. The function returns whether bytes
/// changed.
pub(crate) fn url_decode_uni(value: &mut Vec<u8>, unicode_map: Option<&[i32]>) -> bool {
    let mut out = Vec::with_capacity(value.len());
    let mut i = 0;
    while i < value.len() {
        if value[i] == b'%'
            && i + 2 < value.len()
            && let (Some(hi), Some(lo)) = (hex(value[i + 1]), hex(value[i + 2]))
        {
            let byte = hi * 16 + lo;
            let mapped = unicode_map
                .and_then(|m| m.get(usize::from(byte)))
                .copied()
                .filter(|&cp| cp > 0 && cp <= 0x10ffff)
                .and_then(|cp| u32::try_from(cp).ok())
                .and_then(char::from_u32);
            if let Some(ch) = mapped {
                let mut buf = [0; 4];
                out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
            } else {
                out.push(byte);
            }
            i += 3;
            continue;
        }
        out.push(value[i]);
        i += 1;
    }
    replace(value, out)
}

/// Replaces valid UTF-8 byte sequences with `%uXXXX` escapes, leaving invalid
/// bytes untouched. Supplementary characters use their UTF-16 surrogate pair.
pub(crate) fn utf8_to_unicode(value: &mut Vec<u8>) -> bool {
    let mut out = Vec::with_capacity(value.len());
    let mut i = 0;
    while i < value.len() {
        match std::str::from_utf8(&value[i..]) {
            Ok(s) => {
                append_unicode(&mut out, s);
                break;
            }
            Err(e) => {
                let valid = e.valid_up_to();
                if valid > 0 {
                    if let Ok(s) = std::str::from_utf8(&value[i..i + valid]) {
                        append_unicode(&mut out, s);
                    }
                    i += valid;
                }
                if i < value.len() {
                    out.push(value[i]);
                    i += 1;
                }
            }
        }
    }
    replace(value, out)
}

/// Decodes CSS hexadecimal escapes (one to six hex digits and optional space).
pub(crate) fn css_decode(value: &mut Vec<u8>) -> bool {
    let mut out = Vec::with_capacity(value.len());
    let mut i = 0;
    while i < value.len() {
        if value[i] == b'\\' {
            let start = i;
            i += 1;
            let mut cp = 0u32;
            let mut count = 0;
            while i < value.len() && count < 6 {
                if let Some(d) = hex(value[i]) {
                    cp = cp.saturating_mul(16).saturating_add(u32::from(d));
                    count += 1;
                    i += 1;
                } else {
                    break;
                }
            }
            if count > 0 {
                if i < value.len() && value[i].is_ascii_whitespace() {
                    i += 1;
                }
                push_scalar(&mut out, cp);
                continue;
            }
            if i < value.len() && value[i] != b'\r' && value[i] != b'\n' && value[i] != 0x0c {
                out.push(value[i]);
                i += 1;
            } else if i == value.len() {
                out.extend_from_slice(&value[start..i]);
            }
            continue;
        }
        out.push(value[i]);
        i += 1;
    }
    replace(value, out)
}

/// Decodes JavaScript-style `\\xHH` and `\\uHHHH` sequences. Invalid escapes
/// remain byte-for-byte unchanged.
pub(crate) fn js_decode(value: &mut Vec<u8>) -> bool {
    let mut out = Vec::with_capacity(value.len());
    let mut i = 0;
    while i < value.len() {
        if value[i] == b'\\' && i + 1 < value.len() {
            let n = value[i + 1];
            let width = if n == b'x' {
                2
            } else if n == b'u' {
                4
            } else {
                0
            };
            if width > 0 && i + 2 + width <= value.len() {
                let digits = &value[i + 2..i + 2 + width];
                if let Some(cp) = parse_hex(digits) {
                    push_scalar(&mut out, cp);
                    i += 2 + width;
                    continue;
                }
            }
        }
        out.push(value[i]);
        i += 1;
    }
    replace(value, out)
}

/// Decodes common named and numeric HTML entities; unknown/malformed entities
/// are preserved. Numeric references support decimal and hexadecimal forms.
pub(crate) fn html_entity_decode(value: &mut Vec<u8>) -> bool {
    let mut out = Vec::with_capacity(value.len());
    let mut i = 0;
    while i < value.len() {
        if value[i] == b'&'
            && let Some(end_rel) = value[i + 1..].iter().position(|&b| b == b';')
        {
            let end = i + 1 + end_rel;
            if let Some(bytes) = entity(&value[i + 1..end]) {
                out.extend_from_slice(&bytes);
                i = end + 1;
                continue;
            }
        }
        out.push(value[i]);
        i += 1;
    }
    replace(value, out)
}

/// Decodes C-like backslash escapes, octal escapes, and `\\xHH` sequences.
/// Incomplete or invalid escape sequences are retained literally.
pub(crate) fn escape_seq_decode(value: &mut Vec<u8>) -> bool {
    let mut out = Vec::with_capacity(value.len());
    let mut i = 0;
    while i < value.len() {
        if value[i] != b'\\' {
            out.push(value[i]);
            i += 1;
            continue;
        }
        if i + 1 >= value.len() {
            out.push(b'\\');
            i += 1;
            continue;
        }
        let c = value[i + 1];
        let simple = match c {
            b'n' => Some(b'\n'),
            b'r' => Some(b'\r'),
            b't' => Some(b'\t'),
            b'f' => Some(0x0c),
            b'v' => Some(0x0b),
            b'a' => Some(0x07),
            b'b' => Some(0x08),
            b'\\' => Some(b'\\'),
            b'\'' => Some(b'\''),
            b'"' => Some(b'"'),
            b'?' => Some(b'?'),
            _ => None,
        };
        if let Some(b) = simple {
            out.push(b);
            i += 2;
            continue;
        }
        if c == b'x'
            && i + 3 < value.len()
            && let (Some(a), Some(b)) = (hex(value[i + 2]), hex(value[i + 3]))
        {
            out.push(a * 16 + b);
            i += 4;
            continue;
        }
        if (b'0'..=b'7').contains(&c) {
            let mut n = 0u16;
            let mut j = i + 1;
            let mut count = 0;
            while j < value.len() && count < 3 && (b'0'..=b'7').contains(&value[j]) {
                n = n * 8 + u16::from(value[j] - b'0');
                j += 1;
                count += 1;
            }
            out.push(n as u8);
            i = j;
            continue;
        }
        out.extend_from_slice(&value[i..i + 2]);
        i += 2;
    }
    replace(value, out)
}

fn replace(dst: &mut Vec<u8>, src: Vec<u8>) -> bool {
    if *dst == src {
        false
    } else {
        *dst = src;
        true
    }
}
fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
fn parse_hex(s: &[u8]) -> Option<u32> {
    s.iter()
        .try_fold(0u32, |n, &b| Some(n * 16 + u32::from(hex(b)?)))
}
fn push_scalar(out: &mut Vec<u8>, cp: u32) {
    if let Some(c) = char::from_u32(cp) {
        let mut buf = [0; 4];
        out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
    } else {
        out.extend_from_slice("�".as_bytes());
    }
}
fn append_unicode(out: &mut Vec<u8>, s: &str) {
    for c in s.chars() {
        let cp = c as u32;
        if cp <= 0xffff {
            out.extend_from_slice(format!("%u{cp:04X}").as_bytes());
        } else {
            let n = cp - 0x10000;
            out.extend_from_slice(
                format!("%u{:04X}%u{:04X}", 0xd800 + (n >> 10), 0xdc00 + (n & 0x3ff)).as_bytes(),
            );
        }
    }
}
fn entity(s: &[u8]) -> Option<Vec<u8>> {
    match s {
        b"amp" => Some(b"&".to_vec()),
        b"lt" => Some(b"<".to_vec()),
        b"gt" => Some(b">".to_vec()),
        b"quot" => Some(b"\"".to_vec()),
        b"apos" => Some(b"'".to_vec()),
        b"nbsp" => Some("\u{a0}".as_bytes().to_vec()),
        _ if s.starts_with(b"#") => {
            let (radix, digits) = if s.get(1).is_some_and(|&b| b == b'x' || b == b'X') {
                (16, &s[2..])
            } else {
                (10, &s[1..])
            };
            let n = digits.iter().try_fold(0u32, |n, &b| {
                let d = if radix == 16 {
                    hex(b)?
                } else if b.is_ascii_digit() {
                    b - b'0'
                } else {
                    return None;
                };
                Some(n.saturating_mul(radix).saturating_add(u32::from(d)))
            })?;
            char::from_u32(n).map(|c| c.to_string().into_bytes())
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(f: fn(&mut Vec<u8>) -> bool, input: &[u8], expected: &[u8]) {
        let mut v = input.to_vec();
        assert!(f(&mut v));
        assert_eq!(v, expected);
    }
    #[test]
    fn url_and_mapping() {
        let mut v = b"a%20%Q1%41".to_vec();
        assert!(url_decode_uni(&mut v, None));
        assert_eq!(v, b"a %Q1A");
        let mut map = vec![-1; 256];
        map[0x80] = 0x20ac;
        let mut v = b"%80".to_vec();
        assert!(url_decode_uni(&mut v, Some(&map)));
        assert_eq!(v, "€".as_bytes());
    }
    #[test]
    fn utf8_and_invalid() {
        run(
            utf8_to_unicode,
            "Aé😀".as_bytes(),
            b"%u0041%u00E9%uD83D%uDE00",
        );
        let mut invalid = vec![0xff];
        assert!(!utf8_to_unicode(&mut invalid));
        assert_eq!(invalid, [0xff]);
    }
    #[test]
    fn css_valid_invalid() {
        run(css_decode, b"\\41 B\\x\\", b"ABx\\");
    }
    #[test]
    fn js_valid_invalid() {
        run(js_decode, b"\\x41\\u20AC\\uZZZZ", "A€\\uZZZZ".as_bytes());
    }
    #[test]
    fn entities() {
        run(
            html_entity_decode,
            b"&lt;&amp;&#65;&#x1F600;&nope",
            "<&A😀&nope".as_bytes(),
        );
    }
    #[test]
    fn escape_sequences() {
        run(escape_seq_decode, b"a\\n\\101\\x42\\q\\", b"a\nAB\\q\\");
    }
}
