//! Binary encoding and digest transformations.
//!
//! The functions operate on byte vectors so decoded data need not be UTF-8.

use base64::Engine as _;

/// Apply a codec transformation by its ModSecurity name.
///
/// Returns whether the supplied name is supported. A supported transformation
/// may leave the input unchanged when its input is malformed.
pub(crate) fn apply_codec(name: &[u8], value: &mut Vec<u8>) -> bool {
    match name {
        b"base64Decode" => {
            base64_decode(value, false);
            true
        }
        b"base64DecodeExt" => {
            base64_decode(value, true);
            true
        }
        b"base64Encode" => {
            *value = base64::engine::general_purpose::STANDARD
                .encode(&*value)
                .into_bytes();
            true
        }
        b"hexDecode" => {
            hex_decode(value);
            true
        }
        b"hexEncode" => {
            hex_encode(value);
            true
        }
        b"md5" => {
            digest::<md5::Md5>(value);
            true
        }
        b"sha1" => {
            digest::<sha1::Sha1>(value);
            true
        }
        b"sqlHexDecode" => {
            sql_hex_decode(value);
            true
        }
        b"urlDecode" => {
            url_decode(value);
            true
        }
        b"urlEncode" => {
            url_encode(value);
            true
        }
        _ => false,
    }
}

fn base64_decode(value: &mut Vec<u8>, extended: bool) {
    let filtered: Vec<u8> = value
        .iter()
        .copied()
        .filter(|b| b.is_ascii_alphanumeric() || matches!(*b, b'+' | b'/' | b'=' | b'-' | b'_'))
        .collect();
    let normalized: Vec<u8> = if extended {
        filtered
            .iter()
            .map(|b| match b {
                b'-' => b'+',
                b'_' => b'/',
                other => *other,
            })
            .collect()
    } else {
        filtered
    };
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(&normalized)
        .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(&normalized));
    if let Ok(decoded) = decoded {
        *value = decoded;
    }
}

fn hex_decode(value: &mut Vec<u8>) {
    let mut out = Vec::with_capacity(value.len() / 2);
    for pair in value.as_chunks::<2>().0 {
        let (Some(hi), Some(lo)) = (hex_value(pair[0]), hex_value(pair[1])) else {
            break;
        };
        out.push((hi << 4) | lo);
    }
    *value = out;
}

fn sql_hex_decode(value: &mut Vec<u8>) {
    let bytes = value
        .strip_prefix(b"0x")
        .or_else(|| value.strip_prefix(b"0X"))
        .unwrap_or(value);
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        let (Some(hi), Some(lo)) = (hex_value(pair[0]), hex_value(pair[1])) else {
            break;
        };
        out.push((hi << 4) | lo);
    }
    *value = out;
}

fn hex_value(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn hex_encode(value: &mut Vec<u8>) {
    let mut out = Vec::with_capacity(value.len().saturating_mul(2));
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for &b in value.iter() {
        out.push(HEX[(b >> 4) as usize]);
        out.push(HEX[(b & 15) as usize]);
    }
    *value = out;
}

fn digest<D: md5::Digest>(value: &mut Vec<u8>) {
    *value = D::digest(&*value).to_vec();
}

fn url_decode(value: &mut Vec<u8>) {
    let mut out = Vec::with_capacity(value.len());
    let mut i = 0;
    while i < value.len() {
        if value[i] == b'%'
            && i + 2 < value.len()
            && let (Some(a), Some(b)) = (hex_value(value[i + 1]), hex_value(value[i + 2]))
        {
            out.push((a << 4) | b);
            i += 3;
            continue;
        }
        out.push(value[i]);
        i += 1;
    }
    *value = out;
}

fn url_encode(value: &mut Vec<u8>) {
    let mut out = Vec::with_capacity(value.len().saturating_mul(3));
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for &b in value.iter() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b);
        } else {
            out.extend_from_slice(&[b'%', HEX[(b >> 4) as usize], HEX[(b & 15) as usize]]);
        }
    }
    *value = out;
}

#[cfg(test)]
mod tests {
    use super::apply_codec;

    fn run(name: &[u8], input: &[u8]) -> Vec<u8> {
        let mut v = input.to_vec();
        assert!(apply_codec(name, &mut v));
        v
    }

    #[test]
    fn encodings_round_trip_binary_data() {
        let bytes = [0, 0xff, b'a', b' '];
        assert_eq!(run(b"base64Decode", &run(b"base64Encode", &bytes)), bytes);
        assert_eq!(run(b"hexDecode", &run(b"hexEncode", &bytes)), bytes);
        assert_eq!(run(b"urlDecode", &run(b"urlEncode", &bytes)), bytes);
    }

    #[test]
    fn malformed_decode_is_bounded_and_keeps_binary() {
        assert_eq!(run(b"hexDecode", b"41fg42"), b"A");
        assert_eq!(run(b"sqlHexDecode", b"0x00ffz"), [0, 255]);
        assert_eq!(run(b"urlDecode", b"%00%Q1%"), [0, b'%', b'Q', b'1', b'%']);
    }

    #[test]
    fn digest_outputs_reference_vectors() {
        assert_eq!(
            run(b"md5", b"abc"),
            [
                0x90, 0x01, 0x50, 0x98, 0x3c, 0xd2, 0x4f, 0xb0, 0xd6, 0x96, 0x3f, 0x7d, 0x28, 0xe1,
                0x7f, 0x72
            ]
        );
        assert_eq!(
            run(b"sha1", b"abc"),
            [
                0xa9, 0x99, 0x3e, 0x36, 0x47, 0x06, 0x81, 0x6a, 0xba, 0x3e, 0x25, 0x71, 0x78, 0x50,
                0xc2, 0x6c, 0x9c, 0xd0, 0xd8, 0x9d
            ]
        );
    }

    #[test]
    fn extended_base64_and_dispatch() {
        assert_eq!(run(b"base64DecodeExt", b"_w"), [255]);
        let mut value = b"x".to_vec();
        assert!(!apply_codec(b"unknown", &mut value));
        assert_eq!(value, b"x");
    }
}
