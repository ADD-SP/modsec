//! Byte-oriented multipart/form-data body processing.
//!
//! # Semantics and limitations
//! This parser extracts ordered form fields and file metadata without writing files. File
//! payloads remain borrowed ranges into the original request body. It recognizes the
//! ModSecurity 3.0.17 multipart flags represented here, but deliberately omits temporary-file
//! creation, upload retention/deletion, filesystem permissions, transaction collections, and
//! the reference parser's streaming buffer state machine. Input is supplied as a complete body.

use std::ops::Range;

/// Configurable resource limits. Defaults match the reference content-type header limit;
/// part-count and part-header limits are unbounded unless explicitly supplied.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Limits {
    /// Maximum content-type byte length (reference behavior: 1024).
    pub content_type_bytes: usize,
    /// Optional maximum number of parts.
    pub parts: Option<usize>,
    /// Optional maximum aggregate bytes of part headers.
    pub header_bytes: Option<usize>,
}

impl Limits {
    /// Limits modeled on ModSecurity 3.0.17's content-type validation.
    pub const fn modsecurity() -> Self {
        Self {
            content_type_bytes: 1024,
            parts: None,
            header_bytes: None,
        }
    }
}

/// Observable multipart anomaly indicators.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Flags {
    pub error: bool,
    pub data_before: bool,
    pub data_after: bool,
    pub duplicate_part_header: bool,
    pub header_folding: bool,
    pub boundary_quoted: bool,
    pub lf_line: bool,
    pub crlf_line: bool,
    pub unmatched_boundary: bool,
    pub boundary_whitespace: bool,
    pub missing_semicolon: bool,
    pub invalid_quoting: bool,
    pub invalid_part: bool,
    pub invalid_header_folding: bool,
    pub file_limit_exceeded: bool,
    pub strict_error: bool,
}

/// Extracted part, in wire order; data range excludes the framing CRLF.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Part<'a> {
    /// Name parameter, if present.
    pub name: Option<&'a [u8]>,
    /// Filename parameter, if present. `filename*` takes precedence.
    pub filename: Option<Vec<u8>>,
    /// Raw part body, borrowed from the original request.
    pub data: &'a [u8],
    /// Byte range of `data` in the request body.
    pub data_range: Range<usize>,
    /// Header lines in original order, with original byte spelling.
    pub headers: Vec<(&'a [u8], &'a [u8])>,
}

/// Result of parsing one complete multipart request body.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Parsed<'a> {
    pub boundary: Vec<u8>,
    pub parts: Vec<Part<'a>>,
    pub flags: Flags,
    /// First structural error, if parsing could not continue.
    pub error: Option<Error>,
    /// Bytes outside recognized multipart framing.
    pub request_body_no_files_length: usize,
}

/// Structured parse failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidContentType,
    MissingBoundary,
    InvalidBoundary,
    MalformedBody,
    LimitExceeded(&'static str),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidContentType => f.write_str("invalid multipart content type"),
            Self::MissingBoundary => f.write_str("multipart boundary not found"),
            Self::InvalidBoundary => f.write_str("invalid multipart boundary"),
            Self::MalformedBody => f.write_str("malformed multipart body"),
            Self::LimitExceeded(name) => write!(f, "multipart {name} limit exceeded"),
        }
    }
}
impl std::error::Error for Error {}

/// Parse a complete request body with ModSecurity-like default header handling.
pub fn parse<'a>(content_type: &[u8], body: &'a [u8]) -> Parsed<'a> {
    parse_with_limits(content_type, body, Limits::modsecurity())
}

/// Parse a complete request body while applying caller-supplied resource limits.
pub fn parse_with_limits<'a>(content_type: &[u8], body: &'a [u8], limits: Limits) -> Parsed<'a> {
    let mut result = Parsed {
        boundary: Vec::new(),
        parts: Vec::new(),
        flags: Flags::default(),
        error: None,
        request_body_no_files_length: 0,
    };
    let fail = |r: &mut Parsed<'a>, e| {
        r.flags.error = true;
        r.error = Some(e);
    };
    if content_type.len() > limits.content_type_bytes.max(1024)
        || !content_type
            .get(..19)
            .is_some_and(|p| p.eq_ignore_ascii_case(b"multipart/form-data"))
    {
        fail(&mut result, Error::InvalidContentType);
        return result;
    }
    let lower: Vec<u8> = content_type.iter().map(u8::to_ascii_lowercase).collect();
    let mut positions = lower
        .windows(8)
        .enumerate()
        .filter(|(_, w)| *w == b"boundary")
        .map(|(i, _)| i);
    let Some(pos) = positions.next() else {
        fail(&mut result, Error::MissingBoundary);
        return result;
    };
    if positions.next().is_some() {
        fail(&mut result, Error::InvalidBoundary);
        return result;
    }
    let tail = &content_type[pos + 8..];
    let Some(eq) = tail.iter().position(|b| *b == b'=') else {
        fail(&mut result, Error::InvalidBoundary);
        return result;
    };
    if !tail[..eq].iter().all(u8::is_ascii_whitespace) {
        fail(&mut result, Error::InvalidBoundary);
        return result;
    }
    if tail[..eq].iter().any(u8::is_ascii_whitespace)
        || tail.get(eq + 1).is_some_and(u8::is_ascii_whitespace)
    {
        result.flags.boundary_whitespace = true;
    }
    let mut b = trim_ascii(&tail[eq + 1..]);
    if b.first() == Some(&b'"') && b.last() == Some(&b'"') && b.len() >= 2 {
        result.flags.boundary_quoted = true;
        b = &b[1..b.len() - 1];
    } else if b.first() == Some(&b'"') || b.last() == Some(&b'"') {
        fail(&mut result, Error::InvalidBoundary);
        return result;
    }
    if b.is_empty()
        || b.len() > 70
        || !b.iter().enumerate().all(|(i, c)| {
            c.is_ascii_alphanumeric()
                || b"'()+_,-./:=?".contains(c)
                || (*c == b' ' && i + 1 < b.len())
        })
    {
        fail(&mut result, Error::InvalidBoundary);
        return result;
    }
    result.boundary = b.to_vec();
    let mut marker = b"--".to_vec();
    marker.extend_from_slice(b);
    let Some(mut at) = body.windows(marker.len()).position(|w| w == marker) else {
        result.flags.unmatched_boundary = true;
        fail(&mut result, Error::MalformedBody);
        return result;
    };
    if at > 0 {
        result.flags.data_before = true;
        result.request_body_no_files_length += at;
    }
    loop {
        at += marker.len();
        if body.get(at..at + 2) == Some(b"--") {
            at += 2;
            if at < body.len() {
                result.flags.data_after = true;
                result.request_body_no_files_length += body.len() - at;
            }
            break;
        }
        let Some(after_line) = line_end(body, at, &mut result.flags) else {
            fail(&mut result, Error::MalformedBody);
            break;
        };
        let mut cursor = after_line.1;
        let mut headers: Vec<(&'a [u8], &'a [u8])> = Vec::new();
        let mut header_bytes = 0usize;
        loop {
            let Some(end) = line_end(body, cursor, &mut result.flags) else {
                fail(&mut result, Error::MalformedBody);
                return result;
            };
            let line = &body[cursor..end.0];
            header_bytes += end.1 - cursor;
            cursor = end.1;
            header_bytes += end.1 - cursor;
            if line.is_empty() {
                break;
            }
            if line[0] == b' ' || line[0] == b'\t' {
                result.flags.header_folding = true;
                result.flags.invalid_header_folding = true;
            }
            let Some(colon) = line.iter().position(|x| *x == b':') else {
                result.flags.invalid_part = true;
                continue;
            };
            let key = &line[..colon];
            let val = trim_ascii(&line[colon + 1..]);
            if headers.iter().any(|(k, _)| k.eq_ignore_ascii_case(key)) {
                result.flags.duplicate_part_header = true;
            }
            headers.push((key, val));
            if limits.header_bytes.is_some_and(|max| header_bytes > max) {
                fail(&mut result, Error::LimitExceeded("header"));
                return result;
            }
        }
        let mut candidate = None;
        for (i, byte) in body[cursor..].iter().enumerate() {
            if *byte != b'\n' {
                continue;
            }
            let marker_at = cursor + i + 1;
            if body.get(marker_at..marker_at + marker.len()) == Some(marker.as_slice()) {
                candidate = Some((i + 1, marker_at));
                break;
            }
        }
        let Some((next_rel, marker_at)) = candidate else {
            result.flags.unmatched_boundary = true;
            fail(&mut result, Error::MalformedBody);
            break;
        };
        let data_start = cursor;
        let boundary_start = cursor + next_rel
            - if body.get(marker_at.wrapping_sub(2)..marker_at) == Some(b"\r\n") {
                2
            } else {
                1
            };
        let data_end = boundary_start;
        let disp = headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(b"content-disposition"))
            .map(|(_, v)| *v);
        let (name, filename) = disp.map(parse_disposition).unwrap_or((None, None));
        let data = &body[data_start..data_end];
        result.request_body_no_files_length += data.len();
        result.parts.push(Part {
            name,
            filename,
            data,
            data_range: data_start..data_end,
            headers,
        });
        if limits.parts.is_some_and(|max| result.parts.len() > max) {
            result.flags.file_limit_exceeded = true;
            fail(&mut result, Error::LimitExceeded("part"));
            break;
        }
        at = boundary_start
            + if body.get(boundary_start..boundary_start + 2) == Some(b"\r\n") {
                2
            } else {
                1
            };
        if body.get(at..at + marker.len()) != Some(marker.as_slice()) {
            result.flags.unmatched_boundary = true;
            fail(&mut result, Error::MalformedBody);
            break;
        }
    }
    result
}

fn trim_ascii(mut s: &[u8]) -> &[u8] {
    while s.first().is_some_and(u8::is_ascii_whitespace) {
        s = &s[1..];
    }
    while s.last().is_some_and(u8::is_ascii_whitespace) {
        s = &s[..s.len() - 1];
    }
    s
}
fn line_end(b: &[u8], at: usize, flags: &mut Flags) -> Option<(usize, usize)> {
    let rel = b.get(at..)?.iter().position(|x| *x == b'\n')?;
    let n = at + rel;
    if n > at && b[n - 1] == b'\r' {
        flags.crlf_line = true;
        Some((n - 1, n + 1))
    } else {
        flags.lf_line = true;
        Some((n, n + 1))
    }
}
fn parse_disposition(v: &[u8]) -> (Option<&[u8]>, Option<Vec<u8>>) {
    let mut name = None;
    let mut filename = None;
    for p in v.split(|x| *x == b';').skip(1) {
        let Some(eq) = p.iter().position(|x| *x == b'=') else {
            continue;
        };
        let key = trim_ascii(&p[..eq]);
        let mut val = trim_ascii(&p[eq + 1..]);
        let quoted =
            val.len() >= 2 && (val[0] == b'"' || val[0] == b'\'') && val[val.len() - 1] == val[0];
        if quoted {
            val = &val[1..val.len() - 1];
        }
        if key.eq_ignore_ascii_case(b"name") && name.is_none() {
            name = Some(val);
        }
        if (key.eq_ignore_ascii_case(b"filename") || key.eq_ignore_ascii_case(b"filename*"))
            && filename.is_none()
        {
            filename = Some(val.iter().copied().filter(|x| *x != b'\\').collect());
        }
    }
    (name, filename)
}

#[cfg(test)]
mod tests {
    use super::*;
    const CT: &[u8] = b"multipart/form-data; boundary=abc";

    #[test]
    fn fields_files_order_ranges_and_binary_payload_are_preserved() {
        let body = b"--abc\r\nContent-Disposition: form-data; name=\"field\"\r\n\r\nhello\r\n--abc\r\nContent-Disposition: form-data; name=\"upload\"; filename=\"a.bin\"\r\nContent-Type: application/octet-stream\r\n\r\n\0\xffX\r\n--abc--\r\n";
        let out = parse(CT, body);
        assert_eq!(out.error, None);
        assert_eq!(out.parts.len(), 2);
        assert_eq!(out.parts[0].name, Some(&b"field"[..]));
        assert_eq!(out.parts[0].data, b"hello");
        assert_eq!(out.parts[1].filename.as_deref(), Some(&b"a.bin"[..]));
        assert_eq!(out.parts[1].data, b"\0\xffX");
        assert_eq!(&body[out.parts[1].data_range.clone()], out.parts[1].data);
        assert!(out.flags.crlf_line && !out.flags.lf_line);
    }

    #[test]
    fn quoted_boundary_lf_lines_and_preamble_epilogue_are_reported() {
        let body = b"preamble\n--b\nContent-Disposition: form-data; name=x\n\ny\n--b--tail";
        let out = parse(b"multipart/form-data; boundary=\"b\"", body);
        assert_eq!(out.parts[0].data, b"y");
        assert!(out.flags.boundary_quoted && out.flags.lf_line);
        assert!(out.flags.data_before && out.flags.data_after);
    }

    #[test]
    fn malformed_inputs_and_limits_are_structured() {
        assert_eq!(
            parse(b"text/plain", b"").error,
            Some(Error::InvalidContentType)
        );
        assert_eq!(
            parse(b"multipart/form-data", b"").error,
            Some(Error::MissingBoundary)
        );
        let body = b"--abc\r\nX: y\r\n\r\nz\r\n--abc--";
        let limited = parse_with_limits(
            CT,
            body,
            Limits {
                parts: Some(0),
                ..Limits::modsecurity()
            },
        );
        assert_eq!(limited.error, Some(Error::LimitExceeded("part")));
        let malformed = parse(CT, b"--abc\r\nnot a header\r\n\r\nx");
        assert_eq!(malformed.error, Some(Error::MalformedBody));
        assert!(malformed.flags.unmatched_boundary);
    }
}
