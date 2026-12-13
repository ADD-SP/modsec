//! Byte-oriented implementations of ModSecurity transformations.

//! Byte-oriented implementations of ModSecurity transformations.
//!

mod codecs;
mod escapes;

/// A recognized built-in transformation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Transform {
    None,
    CmdLine,
    CompressWhitespace,
    Length,
    Lowercase,
    Uppercase,
    ParityEven,
    ParityOdd,
    ParityEven7bit,
    ParityOdd7bit,
    ParityZero7bit,
    Trim,
    TrimLeft,
    TrimRight,
    RemoveNulls,
    RemoveWhitespace,
    RemoveComments,
    RemoveCommentsChar,
    ReplaceNulls,
    ReplaceComments,
    NormalizePath,
    NormalizePathWin,
    UrlDecode,
    UrlDecodeUni,
    UrlEncode,
    Base64Decode,
    Base64Encode,
    HexEncode,
    HexDecode,
    HtmlEntityDecode,
    JsDecode,
    CssDecode,
    Base64DecodeExt,
    Md5,
    Sha1,
    SqlHexDecode,
    Utf8ToUnicode,
    EscapeSeqDecode,
}

impl Transform {
    /// Resolve a transformation name (with or without the `t:` prefix).
    pub fn parse(name: &[u8]) -> Option<Self> {
        let n = if name
            .get(..2)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"t:"))
        {
            &name[2..]
        } else {
            name
        };
        Some(match n.to_ascii_lowercase().as_slice() {
            b"none" => Self::None,
            b"cmdline" => Self::CmdLine,
            b"compresswhitespace" => Self::CompressWhitespace,
            b"length" => Self::Length,
            b"lowercase" => Self::Lowercase,
            b"uppercase" => Self::Uppercase,
            b"parityeven" => Self::ParityEven,
            b"parityodd" => Self::ParityOdd,
            b"parityeven7bit" => Self::ParityEven7bit,
            b"parityodd7bit" => Self::ParityOdd7bit,
            b"parityzero7bit" => Self::ParityZero7bit,
            b"trim" => Self::Trim,
            b"trimleft" => Self::TrimLeft,
            b"trimright" => Self::TrimRight,
            b"removenulls" => Self::RemoveNulls,
            b"removewhitespace" => Self::RemoveWhitespace,
            b"removecomments" => Self::RemoveComments,
            b"removecommentschar" => Self::RemoveCommentsChar,
            b"replacenulls" => Self::ReplaceNulls,
            b"replacecomments" => Self::ReplaceComments,
            b"normalizepath" | b"normalizepathunix" => Self::NormalizePath,
            b"normalizepathwin" => Self::NormalizePathWin,
            b"urldecode" => Self::UrlDecode,
            b"urldecodeuni" => Self::UrlDecodeUni,
            b"urlencode" => Self::UrlEncode,
            b"base64decode" => Self::Base64Decode,
            b"base64encode" => Self::Base64Encode,
            b"hexencode" => Self::HexEncode,
            b"hexdecode" => Self::HexDecode,
            b"htmlentitydecode" => Self::HtmlEntityDecode,
            b"jsdecode" => Self::JsDecode,
            b"cssdecode" => Self::CssDecode,
            b"base64decodeext" => Self::Base64DecodeExt,
            b"md5" => Self::Md5,
            b"sha1" => Self::Sha1,
            b"sqlhexdecode" => Self::SqlHexDecode,
            b"utf8tounicode" => Self::Utf8ToUnicode,
            b"escapeseqdecode" => Self::EscapeSeqDecode,
            _ => return None,
        })
    }

    /// Apply this transform in place; return whether the bytes changed.
    /// `unicode_map` maps byte values to code points for parity transformations.
    pub fn apply(self, value: &mut Vec<u8>, unicode_map: Option<&[i32]>) -> bool {
        let before = value.clone();
        match self {
            Self::None => (),
            Self::Length => *value = value.len().to_string().into_bytes(),
            Self::Lowercase => value.make_ascii_lowercase(),
            Self::Uppercase => value.make_ascii_uppercase(),
            Self::Trim => trim(value, true, true),
            Self::TrimLeft => trim(value, true, false),
            Self::TrimRight => trim(value, false, true),
            Self::RemoveNulls => value.retain(|&b| b != 0),
            Self::RemoveWhitespace => value.retain(|&b| !is_ws(b)),
            Self::ReplaceNulls => value.iter_mut().for_each(|b| {
                if *b == 0 {
                    *b = b' '
                }
            }),
            Self::CompressWhitespace => compress_ws(value),
            Self::CmdLine => cmd_line(value),
            Self::RemoveComments | Self::RemoveCommentsChar | Self::ReplaceComments => {
                comments(value, self)
            }
            Self::NormalizePath | Self::NormalizePathWin => {
                normalize_path(value, self == Self::NormalizePathWin)
            }
            Self::ParityEven | Self::ParityOdd => {
                parity(value, self == Self::ParityEven, unicode_map)
            }
            Self::ParityEven7bit => parity_7bit(value, true),
            Self::ParityOdd7bit => parity_7bit(value, false),
            Self::ParityZero7bit => value.iter_mut().for_each(|b| *b &= 0x7f),
            Self::UrlDecodeUni => {
                escapes::url_decode_uni(value, unicode_map);
            }
            Self::HtmlEntityDecode => {
                escapes::html_entity_decode(value);
            }
            Self::JsDecode => {
                escapes::js_decode(value);
            }
            Self::CssDecode => {
                escapes::css_decode(value);
            }
            Self::Utf8ToUnicode => {
                escapes::utf8_to_unicode(value);
            }
            Self::EscapeSeqDecode => {
                escapes::escape_seq_decode(value);
            }
            // Codec dispatch distinguishes supported names from actual mutation.
            Self::UrlDecode
            | Self::UrlEncode
            | Self::Base64Decode
            | Self::Base64Encode
            | Self::HexEncode
            | Self::HexDecode
            | Self::Base64DecodeExt
            | Self::Md5
            | Self::Sha1
            | Self::SqlHexDecode => {
                let _supported = codecs::apply_codec(transform_name(self), value);
            }
        }
        *value != before
    }
}

fn transform_name(t: Transform) -> &'static [u8] {
    match t {
        Transform::UrlDecode => b"urlDecode",
        Transform::UrlEncode => b"urlEncode",
        Transform::Base64Decode => b"base64Decode",
        Transform::Base64Encode => b"base64Encode",
        Transform::HexEncode => b"hexEncode",
        Transform::HexDecode => b"hexDecode",
        Transform::Base64DecodeExt => b"base64DecodeExt",
        Transform::Md5 => b"md5",
        Transform::Sha1 => b"sha1",
        Transform::SqlHexDecode => b"sqlHexDecode",
        _ => b"",
    }
}

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}
fn trim(v: &mut Vec<u8>, left: bool, right: bool) {
    let start = if left {
        v.iter().position(|&b| !is_ws(b)).unwrap_or(v.len())
    } else {
        0
    };
    let end = if right {
        v.iter().rposition(|&b| !is_ws(b)).map_or(start, |i| i + 1)
    } else {
        v.len()
    };
    *v = v[start..end.max(start)].to_vec();
}
fn compress_ws(v: &mut Vec<u8>) {
    let mut out = Vec::with_capacity(v.len());
    let mut space = false;
    for &b in v.iter() {
        if is_ws(b) {
            if !space {
                out.push(b' ');
            }
            space = true;
        } else {
            out.push(b);
            space = false;
        }
    }
    *v = out;
}
fn cmd_line(v: &mut Vec<u8>) {
    let mut out = Vec::with_capacity(v.len());
    let mut ws = false;
    for &b in v.iter() {
        if is_ws(b) {
            ws = true;
            continue;
        }
        if ws && !out.is_empty() {
            out.push(b' ');
        }
        ws = false;
        if matches!(b, b'"' | b'\'' | b'^') {
            continue;
        }
        out.push(b.to_ascii_lowercase());
    }
    *v = out;
}
fn comments(v: &mut Vec<u8>, mode: Transform) {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        if v[i..].starts_with(b"/*") {
            if mode == Transform::RemoveCommentsChar {
                out.push(b'/');
            }
            i += 2;
            while i < v.len() && !v[i..].starts_with(b"*/") {
                i += 1;
            }
            if i < v.len() {
                i += 2;
            }
            if mode == Transform::ReplaceComments {
                out.push(b' ');
            }
        } else {
            out.push(v[i]);
            i += 1;
        }
    }
    *v = out;
}
fn parity_7bit(v: &mut [u8], even: bool) {
    for b in v {
        let low = *b & 0x7f;
        let ones = low.count_ones();
        *b = if even {
            low | ((ones % 2) as u8) << 7
        } else {
            low | (((ones + 1) % 2) as u8) << 7
        };
    }
}
fn parity(v: &mut [u8], even: bool, map: Option<&[i32]>) {
    for b in v {
        let cp = map
            .and_then(|m| m.get(*b as usize))
            .copied()
            .unwrap_or(*b as i32);
        if (cp % 2 == 0) != even {
            *b = b' ';
        }
    }
}
fn normalize_path(v: &mut Vec<u8>, win: bool) {
    if win {
        for b in v.iter_mut() {
            if *b == b'\\' {
                *b = b'/';
            }
        }
    }
    let absolute = v.first() == Some(&b'/');
    let mut parts: Vec<&[u8]> = Vec::new();
    for p in v.split(|&b| b == b'/') {
        match p {
            b"" | b"." => (),
            b".." => {
                if parts.last().is_some_and(|x| *x != b"..") {
                    parts.pop();
                } else if !absolute {
                    parts.push(p);
                }
            }
            _ => parts.push(p),
        }
    }
    let mut out = Vec::new();
    if absolute {
        out.push(b'/');
    }
    for (i, p) in parts.iter().enumerate() {
        if i != 0 {
            out.push(b'/');
        }
        out.extend_from_slice(p);
    }
    *v = out;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dispatch_aliases_and_unknown() {
        assert_eq!(
            Transform::parse(b"t:normalizePathUnix"),
            Some(Transform::NormalizePath)
        );
        assert_eq!(Transform::parse(b"bogus"), None);
    }
    #[test]
    fn cleaning_and_changed_flag() {
        let mut v = b"  A\t B \0".to_vec();
        assert!(Transform::CompressWhitespace.apply(&mut v, None));
        assert_eq!(v, b" A B \0");
        assert!(!Transform::None.apply(&mut v, None));
        assert!(Transform::RemoveNulls.apply(&mut v, None));
        assert_eq!(v, b" A B ");
    }
    #[test]
    fn comment_and_path_edges() {
        let mut v = b"a/*x*/b/*unfinished".to_vec();
        Transform::ReplaceComments.apply(&mut v, None);
        assert_eq!(v, b"a b ");
        let mut p = b"/a/./b/../c".to_vec();
        Transform::NormalizePath.apply(&mut p, None);
        assert_eq!(p, b"/a/c");
        let mut p = b"a\\b\\..\\c".to_vec();
        Transform::NormalizePathWin.apply(&mut p, None);
        assert_eq!(p, b"a/c");
    }
    #[test]
    fn casing_and_parity() {
        let mut v = b"AbC".to_vec();
        Transform::Lowercase.apply(&mut v, None);
        assert_eq!(v, b"abc");
        let mut v = [1, 2, 255].to_vec();
        Transform::ParityEven.apply(&mut v, None);
        assert_eq!(v, b" \x02 ");
        assert_eq!(
            Transform::parse(b"T:PARITYEVEN7BIT"),
            Some(Transform::ParityEven7bit)
        );
        assert_eq!(
            Transform::parse(b"parityOdd7bit"),
            Some(Transform::ParityOdd7bit)
        );
        assert_eq!(
            Transform::parse(b"parityZero7bit"),
            Some(Transform::ParityZero7bit)
        );
        let mut v = [0x41, 0xff].to_vec();
        Transform::ParityEven7bit.apply(&mut v, None);
        assert_eq!(v, [0x41, 0xff]);
        Transform::ParityZero7bit.apply(&mut v, None);
        assert_eq!(v, [0x41, 0x7f]);
    }
}
