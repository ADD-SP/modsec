//! Minimal borrowed multipart/form-data text-field and filename metadata extraction.
use crate::fields::{ArgumentBytes, OwnedArgument, UploadMetadata};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MultipartError {
    MissingBoundary,
    InvalidBoundary,
    MalformedPart,
    TooManyFields,
}

#[cfg(test)]
pub(crate) fn parse<'a>(
    body: &'a [u8],
    content_type: &[u8],
) -> Result<Vec<OwnedArgument<'a>>, MultipartError> {
    let parsed = parse_with_headers(body, content_type);
    match parsed.error {
        Some(error) => Err(error),
        None => Ok(parsed.data.0),
    }
}

type ParsedMultipart<'a> = (
    Vec<OwnedArgument<'a>>,
    Vec<Option<&'a [u8]>>,
    bool,
    bool,
    Vec<(Vec<u8>, usize)>,
    u8,
    Vec<UploadMetadata<'a>>,
    bool,
    Vec<FilenameParameter<'a>>,
);

#[derive(Debug, Clone)]
pub(crate) struct FilenameParameter<'a> {
    pub(crate) field_name: &'a [u8],
    pub(crate) charset: Vec<u8>,
    pub(crate) language: Vec<u8>,
    pub(crate) filename: Vec<u8>,
}

/// Completed parts and the independent reason parsing stopped. In particular,
/// reaching the local field bound must not erase already parsed collections.
pub(crate) struct MultipartParse<'a> {
    pub(crate) data: ParsedMultipart<'a>,
    pub(crate) error: Option<MultipartError>,
    /// Part headers (including their blank lines) plus non-file values.
    /// Boundary lines and the framing newline before each boundary are excluded.
    pub(crate) no_files_length: usize,
    pub(crate) file_payloads: Vec<&'a [u8]>,
    /// At least one parsed framing line used LF without a preceding CR.
    pub(crate) lf_line: bool,
    /// Parsed framing contains both CRLF and bare-LF line endings.
    pub(crate) crlf_lf_lines: bool,
    /// Native part Content-Disposition filename parameter had invalid quoting.
    pub(crate) invalid_quoting: bool,
}

#[derive(Default)]
struct MultipartDiagnostics {
    saw_lf: bool,
    saw_crlf: bool,
    invalid_quoting: bool,
}

pub(crate) fn parse_with_headers<'a>(body: &'a [u8], content_type: &[u8]) -> MultipartParse<'a> {
    let mut data = ParsedMultipart::default();
    let mut no_files_length = 0;
    let mut file_payloads = Vec::new();
    let mut diagnostics = MultipartDiagnostics::default();
    let error = parse_into(
        body,
        content_type,
        &mut data,
        &mut no_files_length,
        &mut file_payloads,
        &mut diagnostics,
    )
    .err();
    // Native MULTIPART_STRICT_ERROR includes the parser's bare-LF framing
    // diagnostic, in addition to strict boundary parameter syntax.
    data.7 |= diagnostics.saw_lf;
    MultipartParse {
        data,
        error,
        no_files_length,
        file_payloads,
        // Framing is byte-oriented. These facts are transaction-local and
        // intentionally absent when no multipart body was parsed.
        lf_line: diagnostics.saw_lf,
        crlf_lf_lines: diagnostics.saw_lf && diagnostics.saw_crlf,
        invalid_quoting: diagnostics.invalid_quoting,
    }
}

fn parse_into<'a>(
    body: &'a [u8],
    content_type: &[u8],
    parsed: &mut ParsedMultipart<'a>,
    no_files_length: &mut usize,
    file_payloads: &mut Vec<&'a [u8]>,
    diagnostics: &mut MultipartDiagnostics,
) -> Result<(), MultipartError> {
    let boundary = parameter(content_type, b"boundary").ok_or(MultipartError::MissingBoundary)?;
    let strict_error =
        boundary.starts_with(b"\"") || parameter_has_leading_value_space(content_type, b"boundary");
    let quoted_boundary = boundary.starts_with(b"\"");
    let boundary = match boundary.strip_prefix(b"\"") {
        Some(quoted) => quoted
            .strip_suffix(b"\"")
            .filter(|inner| !inner.contains(&b'\"'))
            .ok_or(MultipartError::InvalidBoundary)?,
        None if boundary.contains(&b'\"') => return Err(MultipartError::InvalidBoundary),
        None => boundary,
    };
    if boundary.is_empty()
        || boundary
            .iter()
            .any(|b| *b < 0x20 || *b > 0x7e || *b == b'"')
    {
        return Err(MultipartError::InvalidBoundary);
    }
    let mut delimiter = b"--".to_vec();
    delimiter.extend_from_slice(boundary);
    let mut data = body
        .strip_prefix(delimiter.as_slice())
        .ok_or(MultipartError::MalformedPart)?;
    let (
        result,
        part_headers,
        parsed_quoted,
        _,
        file_sizes,
        unmatched_boundary,
        file_metadata,
        _,
        _,
    ) = parsed;
    *parsed_quoted = quoted_boundary;
    parsed.7 = strict_error;
    if data.starts_with(b"--") {
        return if trim(data[2..].strip_prefix(b"\r\n").unwrap_or(&data[2..])).is_empty() {
            Ok(())
        } else {
            Err(MultipartError::MalformedPart)
        };
    }
    let opening = data;
    data = strip_line_ending(data).ok_or(MultipartError::MalformedPart)?;
    record_line_ending(
        &opening[..opening.len() - data.len()],
        &mut diagnostics.saw_lf,
        &mut diagnostics.saw_crlf,
    );
    loop {
        let (headers, value_start) =
            split_part_headers(data).ok_or(MultipartError::MalformedPart)?;
        record_line_endings(
            &data[..value_start],
            &mut diagnostics.saw_lf,
            &mut diagnostics.saw_crlf,
        );
        // Native accounts for every header line and its terminating blank
        // line, including headers of file parts, before classifying the value.
        *no_files_length += value_start;
        // Find boundary lines without normalizing or copying the borrowed body.
        // Native accepts LF as well as CRLF framing; a preceding CR belongs to
        // framing, not to the part's value.
        let marker = {
            let mut m = b"\n--".to_vec();
            m.extend_from_slice(boundary);
            m
        };
        let marker_start = data[value_start..]
            .windows(marker.len())
            .position(|w| w == marker)
            .ok_or(MultipartError::MalformedPart)?
            + value_start;
        let end = if marker_start > value_start && data[marker_start - 1] == b'\r' {
            marker_start - 1
        } else {
            marker_start
        };
        record_line_endings(
            &data[end..marker_start + 1],
            &mut diagnostics.saw_lf,
            &mut diagnostics.saw_crlf,
        );
        let ordinary_filename = disposition_parameter(headers, b"filename");
        let extended_filename = disposition_parameter(headers, b"filename*");
        diagnostics.invalid_quoting |= ordinary_filename.is_some_and(invalid_parameter_quoting)
            || extended_filename.is_some_and(invalid_parameter_quoting);
        if ordinary_filename.is_none() && extended_filename.is_none() {
            *no_files_length += end - value_start;
        }
        let name = disposition_name(headers).ok_or(MultipartError::MalformedPart)?;
        if let Some(extended) = extended_filename
            && let Some((charset, language)) = extended_prefix(extended)
        {
            let encoded = extended.rsplit(|b| *b == b'\'').next().unwrap_or_default();
            if let Some(filename) = percent_decode(encoded) {
                parsed.8.push(FilenameParameter {
                    field_name: name,
                    charset: charset.to_vec(),
                    language: language.to_vec(),
                    filename,
                });
            }
        }
        // Uploaded-file parts are intentionally not exposed as ordinary ARGS.
        if name.is_empty() {
            // Native finalization ignores parts with an empty field name.
        } else if ordinary_filename.is_some() || extended_filename.is_some() {
            // A present filename* is not a license to fall back to filename
            // when its RFC 5987 framing is malformed.  ModSecurity 3.0.17
            // rejects that metadata pair (while still parsing the part).
            let extended_is_well_formed = extended_filename.is_none_or(|value| {
                extended_prefix(value).is_some_and(|(_, _)| {
                    let encoded = value
                        .rsplit(|byte| *byte == b'\'')
                        .next()
                        .unwrap_or_default();
                    percent_decode(encoded).is_some()
                })
            });
            if extended_is_well_formed && let Some(file_name) = disposition_filename(headers) {
                file_payloads.push(&data[value_start..end]);
                file_sizes.push((name.to_vec(), end - value_start));
                file_metadata.push(UploadMetadata {
                    field_name: name,
                    file_name,
                });
            }
        } else {
            if result.len() == 10_000 {
                return Err(MultipartError::TooManyFields);
            }
            result.push(OwnedArgument {
                name: ArgumentBytes::Borrowed(name),
                value: ArgumentBytes::Borrowed(&data[value_start..end]),
            });
            part_headers.push(Some(headers));
        }
        let after = &data[marker_start + marker.len()..];
        if let Some(tail) = after.strip_prefix(b"--") {
            let before = tail;
            let tail = strip_line_ending(tail).unwrap_or(tail);
            record_line_ending(
                &before[..before.len() - tail.len()],
                &mut diagnostics.saw_lf,
                &mut diagnostics.saw_crlf,
            );
            if !tail.is_empty() {
                return Err(MultipartError::MalformedPart);
            }
            *unmatched_boundary = 2;
            return Ok(());
        }
        data = strip_line_ending(after).ok_or(MultipartError::MalformedPart)?;
        record_line_ending(after, &mut diagnostics.saw_lf, &mut diagnostics.saw_crlf);
    }
}

fn invalid_parameter_quoting(value: &[u8]) -> bool {
    value.starts_with(b"\"") != value.ends_with(b"\"")
        || (value.starts_with(b"\"")
            && (value.len() < 2
                || value[1..value.len() - 1].contains(&b'\"')))
        || (!value.starts_with(b"\"") && value.contains(&b'\"'))
}

fn percent_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        if input[i] == b'%' {
            let hi = *input.get(i + 1)?;
            let lo = *input.get(i + 2)?;
            output.push(hex(hi)?.checked_mul(16)?.checked_add(hex(lo)?)?);
            i += 3;
        } else {
            output.push(input[i]);
            i += 1;
        }
    }
    Some(output)
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn disposition_parameter<'a>(headers: &'a [u8], wanted: &[u8]) -> Option<&'a [u8]> {
    headers.split(|b| *b == b'\n').find_map(|line| {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let (key, value) = line.split_once_byte(b':')?;
        key.eq_ignore_ascii_case(b"content-disposition")
            .then(|| parameter(value, wanted))
            .flatten()
    })
}

fn extended_prefix(value: &[u8]) -> Option<(&[u8], &[u8])> {
    // v3.0.17 does not expose quoted extended filename values as charset or language.
    if value.starts_with(b"\"") || value.ends_with(b"\"") {
        return None;
    }
    let mut pieces = value.splitn(3, |b| *b == b'\'');
    let charset = pieces.next()?;
    let language = pieces.next()?;
    pieces.next()?;
    // Match v3.0.17's MIME charset token scan: alphanumeric bytes and
    // `!#$%&+-^_`{}~` are accepted, but other punctuation ends the token
    // before the required apostrophe and invalidates the parameter.
    (!charset.is_empty()
        && charset
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&+-^_`{}~".contains(byte)))
    .then_some((charset, language))
}

fn parameter_has_leading_value_space(header: &[u8], wanted: &[u8]) -> bool {
    header.split(|b| *b == b';').any(|part| {
        part.split_once_byte(b'=').is_some_and(|(key, value)| {
            key.trim_ascii().eq_ignore_ascii_case(wanted)
                && value.first().is_some_and(u8::is_ascii_whitespace)
        })
    })
}

fn strip_line_ending(data: &[u8]) -> Option<&[u8]> {
    data.strip_prefix(b"\r\n")
        .or_else(|| data.strip_prefix(b"\n"))
}

fn record_line_ending(ending: &[u8], saw_lf: &mut bool, saw_crlf: &mut bool) {
    if ending == b"\n" {
        *saw_lf = true;
    } else if ending == b"\r\n" {
        *saw_crlf = true;
    }
}

fn record_line_endings(bytes: &[u8], saw_lf: &mut bool, saw_crlf: &mut bool) {
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' {
            if index > 0 && bytes[index - 1] == b'\r' {
                *saw_crlf = true;
            } else {
                *saw_lf = true;
            }
        }
    }
}

fn split_part_headers(data: &[u8]) -> Option<(&[u8], usize)> {
    let mut start = 0;
    let mut headers_end = 0;
    loop {
        let end = start + data.get(start..)?.iter().position(|b| *b == b'\n')?;
        let line = data[start..end]
            .strip_suffix(b"\r")
            .unwrap_or(&data[start..end]);
        if line.is_empty() {
            return Some((&data[..headers_end], end + 1));
        }
        headers_end = end - usize::from(data[end - 1] == b'\r');
        start = end + 1;
    }
}

// Parse parameters without treating semicolons inside quoted values as delimiters.
fn parameter<'a>(header: &'a [u8], wanted: &[u8]) -> Option<&'a [u8]> {
    let mut quoted = false;
    let mut start = 0;
    for end in 0..=header.len() {
        let byte = header.get(end).copied();
        if byte == Some(b'"') {
            quoted = !quoted;
        }
        if (byte == Some(b';') && !quoted) || byte.is_none() {
            let part = trim(&header[start..end]);
            if let Some((key, value)) = part.split_once_byte(b'=')
                && key.trim_ascii().eq_ignore_ascii_case(wanted)
            {
                return Some(trim(value));
            }
            start = end + 1;
        }
    }
    None
}

fn disposition_name(headers: &[u8]) -> Option<&[u8]> {
    for line in headers.split(|b| *b == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let (key, value) = line.split_once_byte(b':')?;
        if key.eq_ignore_ascii_case(b"content-disposition") {
            for param in value.split(|b| *b == b';').skip(1) {
                let Some((k, v)) = param.split_once_byte(b'=') else {
                    continue;
                };
                let v = trim(v);
                if k.trim_ascii().eq_ignore_ascii_case(b"name") {
                    let unquoted = v.strip_prefix(b"\"")?.strip_suffix(b"\"")?;
                    return Some(unquoted);
                }
            }
        }
    }
    None
}
// Filename bytes are labels only: never interpreted as paths or opened.
fn disposition_filename(headers: &[u8]) -> Option<&[u8]> {
    headers.split(|b| *b == b'\n').find_map(|line| {
        let (key, value) = line.split_once_byte(b':')?;
        if !key.eq_ignore_ascii_case(b"content-disposition") {
            return None;
        }
        let value = parameter(value, b"filename")?;
        let filename = value.strip_prefix(b"\"")?.strip_suffix(b"\"")?;
        (!filename.is_empty()).then_some(filename)
    })
}

trait ByteSplit {
    fn split_once_byte(&self, byte: u8) -> Option<(&[u8], &[u8])>;
}
impl ByteSplit for [u8] {
    fn split_once_byte(&self, byte: u8) -> Option<(&[u8], &[u8])> {
        let n = self.iter().position(|b| *b == byte)?;
        Some((&self[..n], &self[n + 1..]))
    }
}
fn trim(s: &[u8]) -> &[u8] {
    s.trim_ascii()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_invalid_quoting_only_in_part_filename_parameters() {
        let body = b"--b\r\nContent-Disposition: form-data; name=\"x\"; filename=\"broken\r\n\r\ndata\r\n--b--\r\n";
        let parsed = parse_with_headers(body, b"multipart/form-data; boundary=b");
        assert!(parsed.invalid_quoting);

        let valid = b"--b\r\nContent-Disposition: form-data; name=\"x\"; filename=\"ok\"\r\n\r\ndata\r\n--b--\r\n";
        assert!(!parse_with_headers(valid, b"multipart/form-data; boundary=b").invalid_quoting);
        assert!(!parse_with_headers(valid, b"multipart/form-data; boundary=\"b\"").invalid_quoting);
    }

    #[test]
    fn records_bare_lf_and_mixed_line_endings_for_parsed_multipart() {
        for (body, expected_lf, expected_mixed) in [
            (
                b"--b\r\nContent-Disposition: form-data; name=\"x\"\r\n\r\na\r\n--b--\r\n"
                    .as_slice(),
                false,
                false,
            ),
            (
                b"--b\nContent-Disposition: form-data; name=\"x\"\n\na\n--b--\n".as_slice(),
                true,
                false,
            ),
            (
                b"--b\r\nContent-Disposition: form-data; name=\"x\"\n\na\n--b--\r\n".as_slice(),
                true,
                true,
            ),
        ] {
            let parsed = parse_with_headers(body, b"multipart/form-data; boundary=b");
            assert_eq!(parsed.error, None);
            assert_eq!(parsed.lf_line, expected_lf);
            assert_eq!(parsed.crlf_lf_lines, expected_mixed);
        }

        // Newlines in an opaque part payload are not multipart framing facts.
        for payload in [b"left\nright".as_slice(), b"left\r\nright\nnext"] {
            let mut body = b"--b\r\nContent-Disposition: form-data; name=\"x\"\r\n\r\n".to_vec();
            body.extend_from_slice(payload);
            body.extend_from_slice(b"\r\n--b--\r\n");
            let parsed = parse_with_headers(&body, b"multipart/form-data; boundary=b");
            assert_eq!(parsed.error, None);
            assert!(!parsed.lf_line);
            assert!(!parsed.crlf_lf_lines);
        }

        // Strict parameter handling remains observable even when parsing later
        // fails, and framing facts accumulated before the failure are retained.
        let parsed = parse_with_headers(
            b"--b\r\nContent-Disposition: form-data; name=\"x\"\n\na\n--b",
            b"multipart/form-data; boundary=\"b\"",
        );
        assert_eq!(parsed.error, Some(MultipartError::MalformedPart));
        assert!(parsed.lf_line);
        assert!(parsed.crlf_lf_lines);
        assert!(parsed.data.7);
    }

    #[test]
    fn non_file_length_includes_headers_and_excludes_file_values_and_framing() {
        for (newline, expected) in [("\n", 118), ("\r\n", 122)] {
            for value in ["", "leaf", "a\nb"] {
                let body = [
                    "--fruit",
                    "Content-Disposition: form-data; name=\"fruit\"",
                    "",
                    "pear",
                    "--fruit",
                    "Content-Disposition: form-data; name=\"upload\"; filename=\"leaf.txt\"",
                    "",
                    value,
                    "--fruit--",
                    "",
                ]
                .join(newline);
                let parsed =
                    parse_with_headers(body.as_bytes(), b"multipart/form-data; boundary=fruit");
                assert_eq!(parsed.error, None);
                assert_eq!(parsed.no_files_length, expected);
                assert!(parsed.no_files_length <= body.len());
            }
        }
        let parsed = parse_with_headers(b"--fruit\nContent-Disposition: form-data; name=\"fruit\"\nX-Fruit: pear\n\npear\n--fruit--\n", b"multipart/form-data; boundary=fruit");
        assert_eq!(parsed.error, None);
        assert_eq!(parsed.no_files_length, 64);
        assert_eq!(
            parse_with_headers(b"", b"multipart/form-data").error,
            Some(MultipartError::MissingBoundary)
        );
    }

    #[test]
    fn parses_plain_duplicate_and_empty_fields_without_copying() {
        let body = b"--xyz\r\nContent-Disposition: form-data; name=\"fruit\"\r\n\r\napple\r\n--xyz\r\nContent-Disposition: form-data; name=\"fruit\"\r\n\r\n\r\n--xyz--\r\n";
        let fields = parse(body, b"multipart/form-data; boundary=xyz").unwrap();
        assert_eq!(fields.len(), 2);
        assert_eq!(fields[0].name.as_bytes(), b"fruit");
        assert_eq!(fields[0].value.as_bytes(), b"apple");
        assert_eq!(fields[1].value.as_bytes(), b"");
        assert!(matches!(fields[0].value, ArgumentBytes::Borrowed(_)));
    }
    #[test]
    fn keeps_filename_metadata_borrowed_and_file_bytes_out_of_arguments() {
        for label in ["plum", ""] {
            let body = format!(
                "--fruit\r\nContent-Disposition: form-data; name=\"fruit\"; filename=\"apricot.txt\"\r\n\r\n{label}\r\n--fruit--\r\n"
            );
            let (arguments, headers, _, _, sizes, _, metadata, _, _) =
                parse_with_headers(body.as_bytes(), b"multipart/form-data; boundary=fruit").data;
            assert!(arguments.is_empty());
            assert!(headers.is_empty());
            assert_eq!(sizes, vec![(b"fruit".to_vec(), label.len())]);
            assert_eq!(
                metadata,
                vec![UploadMetadata {
                    field_name: b"fruit",
                    file_name: b"apricot.txt",
                }]
            );
            let start = body.as_ptr() as usize;
            let end = start + body.len();
            assert!((start..end).contains(&(metadata[0].file_name.as_ptr() as usize)));
        }
    }

    #[test]
    fn quoted_filename_parameter_spacing_is_parsed_as_file_metadata() {
        for spacing in ["", " ", "\t", " \t"] {
            let body = format!(
                "--b\r\nContent-Disposition: form-data; name=\"upload\"; filename={spacing}\"leaf.txt\"\r\n\r\npayload\r\n--b--\r\n"
            );
            let parsed = parse_with_headers(body.as_bytes(), b"multipart/form-data; boundary=b");
            assert!(parsed.error.is_none());
            assert!(parsed.data.0.is_empty());
            assert_eq!(parsed.data.4, vec![(b"upload".to_vec(), 7)]);
            assert_eq!(parsed.data.6[0].file_name, b"leaf.txt");
        }
        // Whitespace around the parameter name/delimiter is accepted too.
        let body = b"--b\r\nContent-Disposition: form-data; name=\"upload\"; filename \t=\t\"leaf.txt\"\r\n\r\npayload\r\n--b--\r\n";
        let parsed = parse_with_headers(body, b"multipart/form-data; boundary=b");
        assert_eq!(parsed.data.6[0].file_name, b"leaf.txt");
        assert!(parsed.data.0.is_empty());
    }

    #[test]
    fn field_bound_preserves_completed_parts_and_reports_only_the_limit() {
        for count in [10_000, 10_001] {
            let mut body = String::from(
                "--b\r\nContent-Disposition: form-data; name=\"label\"; filename=\"note.txt\"\r\n\r\nabc\r\n",
            );
            for _ in 0..count {
                body.push_str("--b\r\nContent-Disposition: form-data; name=\"first\"\r\nX-Label: retained\r\n\r\nyes\r\n");
            }
            body.push_str("--b--\r\n");
            let parsed =
                parse_with_headers(body.as_bytes(), b"multipart/form-data; boundary=\"b\"");
            assert_eq!(
                parsed.error,
                (count > 10_000).then_some(MultipartError::TooManyFields)
            );
            let (args, headers, quoted, _, sizes, _, metadata, _, _) = parsed.data;
            assert_eq!(args.len(), 10_000);
            assert_eq!(args[0].value.as_bytes(), b"yes");
            assert_eq!(args[9_999].value.as_bytes(), b"yes");
            assert_eq!(headers.len(), args.len());
            assert!(
                headers[0]
                    .unwrap()
                    .windows(17)
                    .any(|w| w == b"X-Label: retained")
            );
            assert!(quoted);
            assert_eq!(sizes, vec![(b"label".to_vec(), 3)]);
            assert_eq!(metadata[0].file_name, b"note.txt");
        }
    }

    #[test]
    fn syntax_error_is_separate_from_completed_parts() {
        let body = b"--b\r\nContent-Disposition: form-data; name=\"first\"\r\n\r\nyes\r\n--b\r\nincomplete";
        let parsed = parse_with_headers(body, b"multipart/form-data; boundary=b");
        assert_eq!(parsed.error, Some(MultipartError::MalformedPart));
        assert_eq!(parsed.data.0.len(), 1);
        assert_eq!(parsed.data.0[0].value.as_bytes(), b"yes");
    }

    #[test]
    fn reports_missing_boundary_and_malformed_body() {
        assert_eq!(
            parse(b"", b"multipart/form-data"),
            Err(MultipartError::MissingBoundary)
        );
        assert_eq!(
            parse(b"ordinary", b"multipart/form-data; boundary=x"),
            Err(MultipartError::MalformedPart)
        );
    }
    #[test]
    fn accepts_quoted_boundary_containing_semicolon() {
        let body =
            b"--a;b\r\nContent-Disposition: form-data; name=\"color\"\r\n\r\nblue\r\n--a;b--\r\n";
        let fields = parse(body, b"multipart/form-data; boundary=\"a;b\"").unwrap();
        assert_eq!(fields[0].value.as_bytes(), b"blue");
    }
}
