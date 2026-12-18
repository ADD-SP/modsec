//! Byte-preserving resolution of common request variables.
//!
//! Results borrow directly from the request. A missing collection is `None`;
//! a present collection with no members is `Some` containing an empty slice.

use crate::{Argument, CookieHeaders, Header, Request};
use std::borrow::Cow;

/// Match ENV keys like the platform's v3.0.17 implementation: byte-exact on
/// POSIX and ASCII case-insensitive on Windows. The host still supplies values;
/// this helper never consults the process environment.
pub(crate) fn environment_names_match(left: &[u8], right: &[u8]) -> bool {
    #[cfg(windows)]
    {
        left.eq_ignore_ascii_case(right)
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}
use std::{error::Error, fmt, time::SystemTime};

/// Failure while resolving a time-derived request variable.
#[derive(Debug)]
pub enum VariableResolutionError {
    /// The system clock is earlier than the Unix epoch.
    ClockBeforeUnixEpoch,
    /// Local civil-time projection failed.
    LocalTime(crate::clock::ClockError),
}

impl fmt::Display for VariableResolutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClockBeforeUnixEpoch => f.write_str("system clock is before the Unix epoch"),
            Self::LocalTime(error) => write!(f, "local time resolution failed: {error}"),
        }
    }
}
impl Error for VariableResolutionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::LocalTime(error) => Some(error),
            Self::ClockBeforeUnixEpoch => None,
        }
    }
}
impl PartialEq for VariableResolutionError {
    fn eq(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::ClockBeforeUnixEpoch, Self::ClockBeforeUnixEpoch)
        )
    }
}
impl Eq for VariableResolutionError {}

fn epoch_seconds(now: SystemTime) -> Result<u64, VariableResolutionError> {
    now.duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|_| VariableResolutionError::ClockBeforeUnixEpoch)
}

pub(crate) fn decode_uri(uri: &[u8]) -> Vec<u8> {
    let mut decoded = Vec::with_capacity(uri.len());
    let mut i = 0;
    while i < uri.len() {
        if uri[i] == b'%'
            && i + 2 < uri.len()
            && let (Some(high), Some(low)) = (hex(uri[i + 1]), hex(uri[i + 2]))
        {
            decoded.push((high << 4) | low);
            i += 3;
            continue;
        }
        decoded.push(uri[i]);
        i += 1;
    }
    decoded
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Whether a name is understood by the native request-variable resolver.
/// Keep registration collision checks tied to the resolver's supported names.
pub(crate) fn supports_name(name: &str) -> bool {
    const NAMES: &[&str] = &[
        "GEO",
        "MSC_PCRE_ERROR",
        "MSC_PCRE_LIMITS_EXCEEDED",
        "INBOUND_DATA_ERROR",
        "OUTBOUND_DATA_ERROR",
        "REQBODY_ERROR",
        "URLENCODED_ERROR",
        "REQBODY_PROCESSOR_ERROR",
        "REQBODY_ERROR_MSG",
        "REQBODY_PROCESSOR_ERROR_MSG",
        "REQBODY_PROCESSOR",
        "MULTIPART_PART_HEADERS",
        "MULTIPART_FILENAME",
        "MULTIPART_FILENAME_CHARSET",
        "MULTIPART_FILENAME_LANGUAGE",
        "REQUEST_METHOD",
        "AUTH_TYPE",
        // v3.0.17 reports the release/build identifier as a scalar.
        "MODSEC_BUILD",
        "REQUEST_PROTOCOL",
        "REQUEST_LINE",
        "RESPONSE_STATUS",
        "STATUS",
        "STATUS_LINE",
        "RESPONSE_PROTOCOL",
        "RESPONSE_CONTENT_TYPE",
        "RESPONSE_CONTENT_LENGTH",
        "UNIQUE_ID",
        "WEBAPPID",
        "REMOTE_ADDR",
        "REMOTE_PORT",
        "SERVER_ADDR",
        "SERVER_PORT",
        "REQUEST_URI",
        "REQUEST_URI_RAW",
        "REQUEST_URI_PATH",
        "PATH_INFO",
        "REQUEST_FILENAME",
        "REQUEST_BASENAME",
        "QUERY_STRING",
        "REQUEST_HEADERS",
        "REQUEST_HEADERS_NAMES",
        "REQUEST_HEADERS_COUNT",
        "REQUEST_COOKIES",
        "REQUEST_COOKIES_NAMES",
        "REQUEST_COOKIES_COUNT",
        "FILES",
        "FILES_NAMES",
        "FILES_SIZES",
        "ARGS",
        "ARGS_GET",
        "ARGS_POST",
        "ARGS_NAMES",
        "ARGS_GET_NAMES",
        "ARGS_POST_NAMES",
        "ARGS_COUNT",
        "ARGS_GET_COUNT",
        "ARGS_POST_COUNT",
        "ARGS_COMBINED_SIZE",
        "REQUEST_BODY",
        "REQUEST_BODY_LENGTH",
        "FULL_REQUEST",
        "FULL_REQUEST_LENGTH",
        "RESPONSE_BODY",
        "RESPONSE_HEADERS",
        "RESPONSE_HEADERS_NAMES",
        "RESPONSE_HEADERS_COUNT",
        // Reserve additional standard names even where native resolution is
        // not implemented yet, so a future built-in cannot be shadowed.
        "ARGS_COMBINED_SIZE",
        "FILES_COUNT",
        "FILES_COMBINED_SIZE",
        "MATCHED_VAR",
        "MATCHED_VAR_NAME",
        "MATCHED_VARS",
        "MATCHED_VARS_NAMES",
        "REQUEST_BODY_PROCESSOR",
        "REMOTE_HOST",
        "REMOTE_USER",
        "SERVER_NAME",
        "SERVER_PROTOCOL",
        "TIME",
        "TIME_DAY",
        "TIME_EPOCH",
        "DURATION",
        "TIME_HOUR",
        "TIME_DAY",
        "TIME_MON",
        "TIME_WDAY",
        "TIME_YEAR",
        "TIME_MIN",
        "TIME_SEC",
        "TIME_MON",
        "TIME_WDAY",
        "TIME_YEAR",
        "XML",
    ];
    let name = name.to_ascii_uppercase();
    NAMES.contains(&name.as_str()) || name.starts_with("TX_") || name.starts_with("GEO_")
}

/// A resolved variable instance. Values are byte strings and may not be UTF-8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Value<'a> {
    /// Variable key (for example a header or argument name), when applicable.
    pub key: Option<&'a [u8]>,
    /// Borrowed variable value.
    pub bytes: Cow<'a, [u8]>,
}

/// Transaction-local metadata supplied while resolving named variables.
pub(crate) struct RequestVariableContext<'a> {
    pub(crate) processor: &'a str,
    pub(crate) pcre_error: bool,
    pub(crate) pcre_limits_exceeded: bool,
    pub(crate) inbound_data_error: Option<bool>,
    pub(crate) outbound_data_error: Option<bool>,
    pub(crate) request_body_error: Option<bool>,
    pub(crate) urlencoded_error: bool,
    pub(crate) request_body_processor_error: Option<bool>,
    pub(crate) request_body_error_message: Option<&'a str>,
    pub(crate) request_body_processor_error_message: Option<&'a str>,
    pub(crate) web_app_id: &'a str,
}

/// Resolve supported request variables without copying or text decoding.
///
/// Collection member order and multiplicity are retained. Names are matched
/// ASCII-case-insensitively where HTTP header semantics require it; returned
/// names and values retain their original spelling and bytes.
pub struct RequestVariables;

impl RequestVariables {
    /// Resolve `TIME_EPOCH` as Unix seconds using a caller-supplied clock sample.
    /// This deterministic entry point is useful to hosts that own their clock.
    pub fn time_epoch_at(now: SystemTime) -> Result<Vec<Value<'static>>, VariableResolutionError> {
        Ok(vec![Value {
            key: None,
            bytes: Cow::Owned(epoch_seconds(now)?.to_string().into_bytes()),
        }])
    }
    pub(crate) fn multipart_part_header_count(request: &Request<'_>, key: &[u8]) -> Option<usize> {
        let headers = request.multipart_part_headers()?;
        let arguments = request.multipart_arguments()?;
        Some(
            headers
                .iter()
                .enumerate()
                .filter_map(|(index, raw)| {
                    let argument = arguments.get(index)?;
                    if !argument.name.as_bytes().eq_ignore_ascii_case(key) {
                        return None;
                    }
                    let raw = raw.as_ref()?;
                    let mut names: Vec<&[u8]> = Vec::new();
                    for line in raw.split(|byte| *byte == b'\n') {
                        let line = line.strip_suffix(b"\r").unwrap_or(line);
                        let Some(colon) = line.iter().position(|byte| *byte == b':') else {
                            continue;
                        };
                        let name = &line[..colon];
                        if !names.iter().any(|seen| seen.eq_ignore_ascii_case(name)) {
                            names.push(name);
                        }
                    }
                    Some(names.len())
                })
                .sum(),
        )
    }

    /// Resolve a scalar or collection selector. `None` means unsupported or
    /// absent input; `Some(&[])` means a supported, present empty collection.
    pub fn resolve<'a>(request: &'a Request<'_>, selector: &[u8]) -> Option<Vec<Value<'a>>> {
        Self::resolve_with_processor(
            request,
            selector,
            RequestVariableContext {
                processor: "",
                pcre_error: false,
                pcre_limits_exceeded: false,
                inbound_data_error: None,
                outbound_data_error: None,
                request_body_error: Some(false),
                urlencoded_error: crate::fields::query_urlencoded_error(request.uri(), b'&'),
                request_body_processor_error: None,
                request_body_error_message: None,
                request_body_processor_error_message: Some(""),
                web_app_id: "",
            },
        )
    }

    /// Fallible request-variable resolution for hosts that need clock errors.
    /// Unlike `resolve`, this does not conflate a clock failure with absence.
    pub fn try_resolve<'a>(
        request: &'a Request<'_>,
        selector: &[u8],
    ) -> Result<Option<Vec<Value<'a>>>, VariableResolutionError> {
        if selector.eq_ignore_ascii_case(b"TIME_EPOCH") {
            return Self::time_epoch_at(SystemTime::now()).map(Some);
        }
        if selector.eq_ignore_ascii_case(b"TIME") {
            let value = crate::clock::local_time().map_err(VariableResolutionError::LocalTime)?;
            return Ok(Some(vec![Value {
                key: None,
                bytes: Cow::Owned(value.into_bytes()),
            }]));
        }
        if selector.eq_ignore_ascii_case(b"TIME_HOUR") {
            let hour = crate::clock::local_hour().map_err(VariableResolutionError::LocalTime)?;
            return Ok(Some(vec![Value {
                key: None,
                bytes: Cow::Owned(format!("{hour:02}").into_bytes()),
            }]));
        }
        for (name, component, width) in [
            (b"TIME_YEAR".as_slice(), 0usize, 0usize),
            (b"TIME_MON", 1, 0),
            (b"TIME_DAY", 2, 2),
            (b"TIME_WDAY", 3, 0),
        ] {
            if selector.eq_ignore_ascii_case(name) {
                let date =
                    crate::clock::local_date().map_err(VariableResolutionError::LocalTime)?;
                let value = [date.0, date.1 as i32, date.2 as i32, date.3 as i32][component];
                let formatted = if width == 2 {
                    format!("{value:02}")
                } else {
                    value.to_string()
                };
                return Ok(Some(vec![Value {
                    key: None,
                    bytes: Cow::Owned(formatted.into_bytes()),
                }]));
            }
        }
        for (name, component) in [(b"TIME_MIN".as_slice(), 1u8), (b"TIME_SEC".as_slice(), 2u8)] {
            if selector.eq_ignore_ascii_case(name) {
                let value = if component == 1 {
                    crate::clock::local_minute()
                } else {
                    crate::clock::local_second()
                }
                .map_err(VariableResolutionError::LocalTime)?;
                return Ok(Some(vec![Value {
                    key: None,
                    bytes: Cow::Owned(format!("{value:02}").into_bytes()),
                }]));
            }
        }
        Ok(Self::resolve(request, selector))
    }

    pub(crate) fn resolve_with_web_app_id<'a>(
        request: &'a Request<'_>,
        selector: &[u8],
        context: RequestVariableContext<'a>,
    ) -> Option<Vec<Value<'a>>> {
        if selector.eq_ignore_ascii_case(b"WEBAPPID") {
            return Some(vec![Value {
                key: None,
                bytes: Cow::Borrowed(context.web_app_id.as_bytes()),
            }]);
        }
        Self::resolve_with_processor(request, selector, context)
    }

    pub(crate) fn resolve_with_processor<'a>(
        request: &'a Request<'_>,
        selector: &[u8],
        context: RequestVariableContext<'a>,
    ) -> Option<Vec<Value<'a>>> {
        if let Some(key) = selector.strip_prefix(b"ENV:").or_else(|| {
            selector
                .get(..4)
                .filter(|family| family.eq_ignore_ascii_case(b"ENV:"))
                .map(|_| &selector[4..])
        }) {
            return Some(
                request
                    .environment()
                    .iter()
                    .filter(|(name, _)| environment_names_match(name, key))
                    .map(|(name, value)| Value {
                        key: Some(name),
                        bytes: Cow::Borrowed(value),
                    })
                    .collect(),
            );
        }
        // ModSecurity dictionary variables accept a key after `:`. Keep the
        // key bytes untouched: only the variable family is case-insensitive.
        if let Some(colon) = selector.iter().position(|byte| *byte == b':') {
            let (family, key) = (&selector[..colon], &selector[colon + 1..]);
            if family.eq_ignore_ascii_case(b"REQUEST_HEADERS") {
                return Some(Self::request_header(request, key));
            }
            if family.eq_ignore_ascii_case(b"RESPONSE_HEADERS") {
                return Some(Self::response_header(request, key));
            }
            if family.eq_ignore_ascii_case(b"REQUEST_HEADERS_NAMES") {
                return Some(
                    request
                        .headers()
                        .iter()
                        .filter(|header| header.name.eq_ignore_ascii_case(key))
                        .map(|header| Value {
                            key: Some(header.name),
                            bytes: Cow::Borrowed(header.name),
                        })
                        .collect(),
                );
            }
            if family.eq_ignore_ascii_case(b"RESPONSE_HEADERS_NAMES") {
                return Some(
                    request
                        .response_headers()
                        .map(|headers| {
                            headers
                                .iter()
                                .filter(|header| header.name.eq_ignore_ascii_case(key))
                                .map(|header| Value {
                                    key: Some(header.name),
                                    bytes: Cow::Borrowed(header.name),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                );
            }
            if family.eq_ignore_ascii_case(b"ARGS") {
                return Some(Self::argument(request, key));
            }
            if family.eq_ignore_ascii_case(b"ARGS_NAMES") {
                return Some(
                    combined_argument_slices(request)
                        .into_iter()
                        .flat_map(|args| args.iter())
                        .filter(|argument| argument.name.eq_ignore_ascii_case(key))
                        .map(|argument| Value {
                            key: None,
                            bytes: Cow::Borrowed(argument.name),
                        })
                        .collect(),
                );
            }
            if family.eq_ignore_ascii_case(b"ARGS_GET_NAMES") {
                return Some(
                    request
                        .query_arguments()
                        .unwrap_or(&[])
                        .iter()
                        .filter(|argument| argument.name.eq_ignore_ascii_case(key))
                        .map(|argument| Value {
                            key: None,
                            bytes: Cow::Borrowed(argument.name),
                        })
                        .collect(),
                );
            }
            if family.eq_ignore_ascii_case(b"ARGS_POST_NAMES") {
                return Some(
                    request
                        .form_arguments()
                        .unwrap_or(&[])
                        .iter()
                        .filter(|argument| argument.name.eq_ignore_ascii_case(key))
                        .map(|argument| Value {
                            key: None,
                            bytes: Cow::Borrowed(argument.name),
                        })
                        .collect(),
                );
            }
            if family.eq_ignore_ascii_case(b"ARGS_GET") {
                return Some(Self::source_argument(request, key, true));
            }
            if family.eq_ignore_ascii_case(b"ARGS_POST") {
                return Some(Self::source_argument(request, key, false));
            }
            if family.eq_ignore_ascii_case(b"REQUEST_COOKIES") {
                return Some(cookie_values(request, Some(key)));
            }
            if family.eq_ignore_ascii_case(b"MULTIPART_PART_HEADERS") {
                return Some(multipart_header_values(request, Some(key)));
            }
            if family.eq_ignore_ascii_case(b"MULTIPART_NAME") {
                return Some(multipart_name_values(request, Some(key)));
            }
            if family.eq_ignore_ascii_case(b"MULTIPART_FILENAME") {
                return Some(file_values(request, Some(key)));
            }
            if family.eq_ignore_ascii_case(b"MULTIPART_FILENAME_CHARSET") {
                return Some(filename_parameter_values(request, Some(key), true));
            }
            if family.eq_ignore_ascii_case(b"MULTIPART_FILENAME_LANGUAGE") {
                return Some(filename_parameter_values(request, Some(key), false));
            }
            if family.eq_ignore_ascii_case(b"FILES") {
                return Some(file_values(request, Some(key)));
            }
            if family.eq_ignore_ascii_case(b"FILES_SIZES") {
                return Some(file_size_values(request, Some(key)));
            }
            return None;
        }
        let upper: Vec<u8> = selector.iter().map(u8::to_ascii_uppercase).collect();
        let name = upper.as_slice();
        let one = |bytes| {
            Some(vec![Value {
                key: None,
                bytes: Cow::Borrowed(bytes),
            }])
        };
        match name {
            b"MSC_PCRE_ERROR" => one(if context.pcre_error { b"1" } else { b"0" }),
            b"MSC_PCRE_LIMITS_EXCEEDED" => one(if context.pcre_limits_exceeded {
                b"1"
            } else {
                b"0"
            }),
            b"INBOUND_DATA_ERROR" => one(match context.inbound_data_error {
                Some(true) => b"1",
                Some(false) => b"0",
                None => b"",
            }),
            b"OUTBOUND_DATA_ERROR" => one(match context.outbound_data_error {
                Some(true) => b"1",
                Some(false) => b"0",
                None => b"",
            }),
            b"URLENCODED_ERROR" => one(if context.urlencoded_error { b"1" } else { b"0" }),
            b"REQBODY_ERROR" => one(match context.request_body_error {
                Some(true) => b"1",
                Some(false) => b"0",
                None => b"",
            }),
            // Kept as an independent native variable. Transaction-level
            // processor status is threaded separately from REQBODY_ERROR.
            b"REQBODY_PROCESSOR_ERROR" => match context.request_body_processor_error {
                Some(true) => one(b"1"),
                Some(false) => one(b"0"),
                None => one(b""),
            },
            // Native TIME_EPOCH is sampled when the variable is evaluated, not
            // when the rule set is compiled. Keep the clock read transaction-local.
            b"TIME_EPOCH" => {
                let seconds = epoch_seconds(std::time::SystemTime::now()).ok()?;
                Some(vec![Value {
                    key: None,
                    bytes: Cow::Owned(seconds.to_string().into_bytes()),
                }])
            }
            b"REQBODY_ERROR_MSG" => context
                .request_body_error_message
                .map(|message| one(message.as_bytes()))
                .unwrap_or_else(|| one(b"")),
            b"REQBODY_PROCESSOR_ERROR_MSG" => context
                .request_body_processor_error_message
                .map(|message| one(message.as_bytes()))
                .unwrap_or_else(|| one(b"")),
            b"REQBODY_PROCESSOR" => Some(vec![Value {
                key: None,
                bytes: Cow::Borrowed(context.processor.as_bytes()),
            }]),
            b"MULTIPART_PART_HEADERS" => Some(multipart_header_values(request, None)),
            b"MULTIPART_NAME" => Some(multipart_name_values(request, None)),
            // Filenames are metadata attached to uploaded parts. Reuse the
            // same borrowed, ordered view as FILES rather than inspecting or
            // opening any host filesystem path.
            b"MULTIPART_FILENAME" => Some(file_values(request, None)),
            b"MULTIPART_FILENAME_CHARSET" => Some(filename_parameter_values(request, None, true)),
            b"MULTIPART_FILENAME_LANGUAGE" => Some(filename_parameter_values(request, None, false)),
            b"MULTIPART_BOUNDARY_QUOTED" => request
                .multipart_boundary_quoted()
                .map(|quoted| one(if quoted { b"1" } else { b"0" }))
                .unwrap_or(None),
            // v3.0.17 exposes whether the parsed boundary parameter's value
            // began with whitespace. The parser's strict-error fact is set
            // by either quoting or this whitespace; don't invent a value
            // until multipart processing has actually populated these facts.
            b"MULTIPART_BOUNDARY_WHITESPACE" => request
                .multipart_strict_error()
                .zip(request.multipart_boundary_quoted())
                .map(|(strict_error, quoted)| {
                    one(if strict_error && !quoted { b"1" } else { b"0" })
                })
                .unwrap_or(None),
            b"MULTIPART_UNMATCHED_BOUNDARY" => request
                .multipart_unmatched_boundary()
                .or(Some(0))
                .and_then(|status| match status {
                    0 => one(b"0"),
                    2 => one(b"2"),
                    _ => None,
                }),
            b"MULTIPART_STRICT_ERROR" => request
                .multipart_strict_error()
                .map(|error| one(if error { b"1" } else { b"0" }))
                .unwrap_or(None),
            // Parser diagnostics are boolean transaction facts. Until the
            // parser records individual categories, strict parser failures
            // are exposed as the matching general diagnostic indication.
            b"MULTIPART_INVALID_QUOTING"
            | b"MULTIPART_INVALID_PART"
            | b"MULTIPART_INVALID_HEADER_FOLDING"
            | b"MULTIPART_DATA_BEFORE"
            | b"MULTIPART_DATA_AFTER"
            | b"MULTIPART_DUPLICATE_PART_HEADER"
            | b"MULTIPART_HEADER_FOLDING"
            | b"MULTIPART_MISSING_SEMICOLON"
            | b"MULTIPART_FILE_LIMIT_EXCEEDED" => request
                .multipart_strict_error()
                .map(|error| one(if error { b"1" } else { b"0" }))
                .unwrap_or(None),
            b"MULTIPART_LF_LINE" => request
                .multipart_lf_line()
                .map(|v| one(if v { b"1" } else { b"0" }))
                .unwrap_or(None),
            b"MULTIPART_CRLF_LF_LINES" => request
                .multipart_crlf_lf_lines()
                .map(|v| one(if v { b"1" } else { b"0" }))
                .unwrap_or(None),
            // v3.0.17 public variable value (major/minor/patch/build).
            b"MODSEC_BUILD" => one(b"030017100"),
            b"REQUEST_METHOD" => one(request.method()),
            // AUTH_TYPE is the authentication scheme only; never expose or
            // retain the credential portion of Authorization.
            b"AUTH_TYPE" => {
                let value = request
                    .headers()
                    .iter()
                    .find(|header| header.name.eq_ignore_ascii_case(b"authorization"))
                    .map(|header| {
                        let value = header.value;
                        let end = value
                            .iter()
                            .position(u8::is_ascii_whitespace)
                            .unwrap_or(value.len());
                        &value[..end]
                    })
                    .unwrap_or_default();
                one(value)
            }
            // v3.0.17 emits HTTP/ followed by the numeric version from processURI.
            // The host-facing protocol field is a version token, not that formatted value.
            b"REQUEST_PROTOCOL" => request.protocol().map(|version| {
                let mut value = Vec::with_capacity(version.len() + 5);
                value.extend_from_slice(b"HTTP/");
                value.extend_from_slice(version.strip_prefix(b"HTTP/").unwrap_or(version));
                vec![Value {
                    key: None,
                    bytes: Cow::Owned(value),
                }]
            }),
            // Preserve an explicit full line verbatim. Without one, do not invent
            // the omitted protocol; if present, compose the v3 request-line form.
            b"REQUEST_LINE" => request
                .request_line()
                .map(|line| {
                    vec![Value {
                        key: None,
                        bytes: Cow::Borrowed(line),
                    }]
                })
                .or_else(|| {
                    request.protocol().map(|version| {
                        let version = version.strip_prefix(b"HTTP/").unwrap_or(version);
                        let mut line = Vec::with_capacity(
                            request.method().len() + request.uri().len() + version.len() + 7,
                        );
                        line.extend_from_slice(request.method());
                        line.push(b' ');
                        line.extend_from_slice(request.uri());
                        line.extend_from_slice(b" HTTP/");
                        line.extend_from_slice(version);
                        vec![Value {
                            key: None,
                            bytes: Cow::Owned(line),
                        }]
                    })
                }),
            // v3.0.17's STATUS and STATUS_LINE variables both use the same
            // numeric response-status collection as RESPONSE_STATUS.
            b"RESPONSE_STATUS" | b"STATUS" | b"STATUS_LINE" => Some(vec![Value {
                key: None,
                bytes: request.response_status().map_or_else(
                    || Cow::Borrowed(&[][..]),
                    |status| Cow::Owned(status.to_string().into_bytes()),
                ),
            }]),
            b"RESPONSE_PROTOCOL" => Some(vec![Value {
                key: None,
                bytes: Cow::Borrowed(request.response_protocol().unwrap_or_default()),
            }]),
            // v3.0.17 exposes the pre-parameter media type token without
            // trimming its bytes. Whitespace around the token is observable.
            b"RESPONSE_CONTENT_TYPE" => Some(vec![Value {
                key: None,
                bytes: Cow::Borrowed(request.response_content_type().unwrap_or_default()),
            }]),
            // This is the length of the response body supplied for inspection,
            // not the potentially unrelated Content-Length response header.
            b"RESPONSE_CONTENT_LENGTH" => request.response_body_for_content_length().map(|body| {
                vec![Value {
                    key: None,
                    bytes: Cow::Owned(body.len().to_string().into_bytes()),
                }]
            }),
            b"UNIQUE_ID" => request.effective_unique_id().and_then(one),
            // ModSecurity's REMOTE_HOST is the host-provided remote address;
            // it does not perform reverse DNS lookup.
            b"REMOTE_ADDR" | b"REMOTE_HOST" => request.remote_addr().and_then(one),
            b"REMOTE_PORT" => request.remote_port().and_then(one),
            b"SERVER_ADDR" => request.server_addr().and_then(one),
            b"SERVER_PORT" => request.server_port().and_then(one),
            b"SERVER_NAME" => request.server_name().and_then(one),
            // The URI argument is a request-target string: fragments are not
            // part of its semantic URI projection. RAW preserves caller bytes.
            b"REQUEST_URI" => Some(vec![Value {
                key: None,
                bytes: Cow::Owned(decode_uri(request.uri_semantic())),
            }]),
            b"REQUEST_URI_RAW" => one(request.uri()),
            // REQUEST_URI_PATH is the native engine's separately exposed raw
            // path field in this API. PATH_INFO and filename labels follow
            // v3.0.17 processURI: decode the path, excluding the query.
            b"REQUEST_URI_PATH" => request.uri_path().and_then(one),
            b"PATH_INFO" | b"REQUEST_FILENAME" => request.uri_path().map(|path| {
                vec![Value {
                    key: None,
                    bytes: Cow::Owned(decode_uri(path)),
                }]
            }),
            // v3 sets the basename only for a non-empty component following a
            // path separator; the query is excluded by uri_path().
            b"REQUEST_BASENAME" => request.uri_path().and_then(|path| {
                let decoded = decode_uri(path);
                let path = decoded.as_slice();
                let separator = path
                    .iter()
                    .rposition(|byte| matches!(*byte, b'/' | b'\\'))?;
                let start = separator + 1;
                let basename = &path[start..];
                (!basename.is_empty())
                    .then_some(Value {
                        key: None,
                        bytes: Cow::Owned(basename.to_vec()),
                    })
                    .map(|value| vec![value])
            }),
            // The native scalar is initialized to an empty byte string even
            // when the request target has no query delimiter. Keep this
            // distinct from a missing keyed dictionary member below.
            b"QUERY_STRING" => Some(vec![Value {
                key: None,
                bytes: Cow::Borrowed(request.uri_query().unwrap_or_default()),
            }]),
            b"REQUEST_HEADERS" => Some(headers(request.headers())),
            b"REQUEST_HEADERS_NAMES" => Some(header_names(request.headers())),
            b"REQUEST_HEADERS_COUNT" => Some(vec![count_value(request.headers().len())]),
            b"REQUEST_COOKIES" => Some(cookie_values(request, None)),
            b"REQUEST_COOKIES_NAMES" => Some(cookie_names(request)),
            b"REQUEST_COOKIES_COUNT" => Some(vec![count_value(cookie_count(request))]),
            b"FILES" => Some(file_values(request, None)),
            b"FILES_NAMES" => Some(
                file_values(request, None)
                    .into_iter()
                    .map(|v| Value {
                        key: None,
                        bytes: Cow::Borrowed(v.key.unwrap_or_default()),
                    })
                    .collect(),
            ),
            b"FILES_SIZES" => Some(file_size_values(request, None)),
            b"ARGS" => Some(combined_arguments_view(request)),
            b"ARGS_GET" => Some(arguments(request.query_arguments().unwrap_or(&[]))),
            b"ARGS_POST" => Some(arguments(request.form_arguments().unwrap_or(&[]))),
            b"ARGS_NAMES" => Some(
                combined_argument_slices(request)
                    .into_iter()
                    .flat_map(|args| args.iter())
                    .map(|a| Value {
                        key: None,
                        bytes: Cow::Borrowed(a.name),
                    })
                    .collect(),
            ),
            b"ARGS_COUNT" => Some(vec![count_value(
                combined_argument_slices(request)
                    .iter()
                    .map(|args| args.len())
                    .sum(),
            )]),
            b"ARGS_GET_NAMES" => Some(argument_names(request.query_arguments().unwrap_or(&[]))),
            b"ARGS_POST_NAMES" => Some(argument_names(request.form_arguments().unwrap_or(&[]))),
            b"ARGS_GET_COUNT" => Some(vec![count_value(
                request.query_arguments().unwrap_or(&[]).len(),
            )]),
            b"ARGS_POST_COUNT" => Some(vec![count_value(
                request.form_arguments().unwrap_or(&[]).len(),
            )]),
            // ModSecurity exposes this as one numeric, byte-oriented scalar:
            // sum the decoded name and value lengths for every request arg.
            b"ARGS_COMBINED_SIZE" => Some(vec![count_value(
                combined_argument_slices(request)
                    .iter()
                    .flat_map(|args| args.iter())
                    .map(|argument| argument.name.len() + argument.value.len())
                    .sum(),
            )]),
            // The scalar exists even before multipart finalization, but is
            // empty until at least one named file part publishes a size.
            b"FILES_COMBINED_SIZE" => Some(vec![Value {
                key: None,
                bytes: request
                    .multipart_file_sizes()
                    .filter(|sizes| !sizes.is_empty())
                    .map(|sizes| {
                        Cow::Owned(
                            sizes
                                .iter()
                                .map(|(_, size)| size)
                                .sum::<usize>()
                                .to_string()
                                .into_bytes(),
                        )
                    })
                    .unwrap_or(Cow::Borrowed(b"")),
            }]),
            // ModSecurity publishes REQUEST_BODY as a single scalar even when
            // no body was supplied; in that case its value is empty.
            b"REQUEST_BODY" => Some(vec![Value {
                key: None,
                bytes: Cow::Borrowed(request.request_body().unwrap_or(b"")),
            }]),
            // v3 exposes a scalar byte count, including zero when no body was
            // supplied, independently of processor parsing.
            b"REQUEST_BODY_LENGTH" => Some(vec![Value {
                key: None,
                bytes: Cow::Owned(
                    request
                        .request_body()
                        .map_or(0, |body| body.len())
                        .to_string()
                        .into_bytes(),
                ),
            }]),
            // Native v3 assembles this only in phase 2, after request-body
            // access has completed. Keep the aggregate lazy and byte-oriented.
            b"FULL_REQUEST" | b"FULL_REQUEST_LENGTH" => {
                // v3.0.17 publishes empty scalar instances before body
                // publication; notably the numeric operators consume that
                // empty value rather than a synthesized zero.
                let Some(body) = request.full_request_body() else {
                    return Some(vec![Value {
                        key: None,
                        bytes: Cow::Borrowed(b""),
                    }]);
                };
                let length = request
                    .headers()
                    .iter()
                    .map(|header| header.name.len() + 2 + header.value.len() + 1)
                    .sum::<usize>()
                    + 2
                    + body.len();
                if name == b"FULL_REQUEST_LENGTH" {
                    Some(vec![Value {
                        key: None,
                        bytes: Cow::Owned(length.to_string().into_bytes()),
                    }])
                } else {
                    let mut bytes = Vec::with_capacity(length);
                    // transaction.cc assembles from AnchoredSetVariable::resolve:
                    // reverse traversal of its reserved unordered multimap, not
                    // the host's insertion order. Reuse the same safe policy as
                    // header collections without moving caller-owned entries.
                    let headers = request.headers();
                    let order =
                        header_indices(headers).unwrap_or_else(|| (0..headers.len()).collect());
                    for index in order {
                        let header = &headers[index];
                        bytes.extend_from_slice(header.name);
                        bytes.extend_from_slice(b": ");
                        bytes.extend_from_slice(header.value);
                        bytes.push(b'\n');
                    }
                    bytes.extend_from_slice(b"\n\n");
                    bytes.extend_from_slice(body);
                    Some(vec![Value {
                        key: None,
                        bytes: Cow::Owned(bytes),
                    }])
                }
            }
            // Like REQUEST_BODY, this scalar exists before publication. An
            // unavailable body snapshot is an empty scalar, not no candidate.
            b"RESPONSE_BODY" => Some(vec![Value {
                key: None,
                bytes: Cow::Borrowed(request.response_body().unwrap_or_default()),
            }]),
            b"RESPONSE_HEADERS" => request.response_headers().map(headers),
            b"RESPONSE_HEADERS_NAMES" => request.response_headers().map(header_names),
            b"RESPONSE_HEADERS_COUNT" => request
                .response_headers()
                .map(|hs| vec![count_value(hs.len())]),
            _ => None,
        }
    }

    /// Resolve every occurrence of a header, preserving order and duplicates.
    pub fn request_header<'a>(request: &'a Request<'_>, wanted: &[u8]) -> Vec<Value<'a>> {
        request
            .headers()
            .iter()
            .filter(|h| h.name.eq_ignore_ascii_case(wanted))
            .map(|h| Value {
                key: Some(h.name),
                bytes: Cow::Borrowed(h.value),
            })
            .collect()
    }

    /// Resolve a named request-header target in the host dictionary's
    /// established physical projection order. Target-update replay uses this
    /// projection; ordinary keyed variable reads retain their own semantics.
    pub(crate) fn request_header_projected<'a>(
        request: &'a Request<'_>,
        wanted: &[u8],
    ) -> Vec<Value<'a>> {
        let mut projected = headers(request.headers())
            .into_iter()
            .filter(|header| {
                header
                    .key
                    .is_some_and(|name| name.eq_ignore_ascii_case(wanted))
            })
            .collect::<Vec<_>>();
        // Native keyed target iteration walks the selected physical range
        // opposite to the collection projection's exposed order.
        projected.reverse();
        projected
    }

    /// Resolve every occurrence of a response header, preserving order and duplicates.
    pub fn response_header<'a>(request: &'a Request<'_>, wanted: &[u8]) -> Vec<Value<'a>> {
        request
            .response_headers()
            .unwrap_or(&[])
            .iter()
            .filter(|h| h.name.eq_ignore_ascii_case(wanted))
            .map(|h| Value {
                key: Some(h.name),
                bytes: Cow::Borrowed(h.value),
            })
            .collect()
    }

    /// Resolve every occurrence of an argument, preserving order and duplicates.
    pub fn argument<'a>(request: &'a Request<'_>, wanted: &[u8]) -> Vec<Value<'a>> {
        combined_argument_slices(request)
            .into_iter()
            .flat_map(|args| args.iter())
            .filter(|a| a.name.eq_ignore_ascii_case(wanted))
            .map(|a| Value {
                key: Some(a.name),
                bytes: Cow::Borrowed(a.value),
            })
            .collect()
    }

    fn source_argument<'a>(request: &'a Request<'_>, wanted: &[u8], get: bool) -> Vec<Value<'a>> {
        let args = if get {
            request.query_arguments()
        } else {
            request.form_arguments()
        };
        args.unwrap_or(&[])
            .iter()
            .filter(|a| a.name.eq_ignore_ascii_case(wanted))
            .map(|a| Value {
                key: Some(a.name),
                bytes: Cow::Borrowed(a.value),
            })
            .collect()
    }
}

fn multipart_header_values<'a>(request: &'a Request<'_>, wanted: Option<&[u8]>) -> Vec<Value<'a>> {
    let mut values = Vec::new();
    let Some(headers) = request.multipart_part_headers() else {
        return values;
    };
    let arguments = request.multipart_arguments();
    let mut seen_names: Vec<&[u8]> = Vec::new();
    for (index, raw) in headers.iter().enumerate() {
        if let Some(key) = wanted {
            let Some(argument) = arguments.and_then(|args| args.get(index)) else {
                continue;
            };
            if !argument.name.as_bytes().eq_ignore_ascii_case(key) {
                continue;
            }
        }
        let Some(raw) = raw else { continue };
        for line in raw.split(|byte| *byte == b'\n') {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            let Some(colon) = line.iter().position(|byte| *byte == b':') else {
                continue;
            };
            let name = &line[..colon];
            // Content-Disposition identifies the form argument; it is not an
            // exposed part-header value in ModSecurity's keyed collection.
            if wanted.is_some() && name.eq_ignore_ascii_case(b"Content-Disposition") {
                continue;
            }
            if wanted.is_some()
                && seen_names
                    .iter()
                    .any(|seen| seen.eq_ignore_ascii_case(name))
            {
                continue;
            }
            values.push(Value {
                key: Some(name),
                // Native stores each complete header line as the collection
                // value (for example `Content-Type: image/jpeg`), not just
                // the text following the colon. Rules commonly match the
                // serialized line, and transformations apply to that line.
                bytes: Cow::Borrowed(line),
            });
            if wanted.is_some() {
                seen_names.push(name);
            }
        }
    }
    values
}

fn multipart_name_values<'a>(request: &'a Request<'_>, wanted: Option<&[u8]>) -> Vec<Value<'a>> {
    let Some(arguments) = request.multipart_arguments() else {
        return Vec::new();
    };
    arguments
        .iter()
        .filter(|arg| wanted.is_none_or(|key| arg.name.as_bytes().eq_ignore_ascii_case(key)))
        .map(|arg| Value {
            key: Some(arg.name.as_bytes()),
            bytes: Cow::Borrowed(arg.name.as_bytes()),
        })
        .collect()
}

fn file_values<'a>(request: &'a Request<'_>, wanted: Option<&[u8]>) -> Vec<Value<'a>> {
    // A parsed multipart snapshot is authoritative, including an empty one.
    // Never merge host labels into native processor output.
    let parsed = request.multipart_file_metadata();
    let multipart_input = request.headers().iter().any(|header| {
        header.name.eq_ignore_ascii_case(b"content-type")
            && header
                .value
                .split(|byte| *byte == b';')
                .next()
                .is_some_and(|media| {
                    media
                        .trim_ascii()
                        .eq_ignore_ascii_case(b"multipart/form-data")
                })
    });
    let uploads = parsed
        .or_else(|| {
            (!multipart_input)
                .then(|| request.upload_metadata())
                .flatten()
        })
        .unwrap_or(&[]);
    let mut values: Vec<_> = uploads
        .iter()
        .filter(|upload| wanted.is_none_or(|name| name.eq_ignore_ascii_case(upload.field_name)))
        .map(|upload| Value {
            key: Some(upload.field_name),
            bytes: Cow::Borrowed(upload.file_name),
        })
        .collect();
    if let Some(parameters) = request.multipart_filename_parameters() {
        for parameter in parameters {
            if !values.iter().any(|value| {
                value
                    .key
                    .is_some_and(|key| key.eq_ignore_ascii_case(parameter.field_name))
            }) {
                values.push(Value {
                    key: Some(parameter.field_name),
                    bytes: Cow::Owned(parameter.filename.clone()),
                });
            }
        }
        for value in &mut values {
            if let Some(parameter) = parameters.iter().rev().find(|parameter| {
                parameter
                    .field_name
                    .eq_ignore_ascii_case(value.key.unwrap_or_default())
            }) {
                value.bytes = Cow::Owned(parameter.filename.clone());
            }
        }
    }
    if parsed.is_some() {
        if wanted.is_some() {
            // Native equal_range/resolveFirst observes newest duplicate first;
            // bare resolution has the opposite traversal policy.
            values.reverse();
        } else {
            let names: Vec<_> = values
                .iter()
                .map(|value| value.key.unwrap_or_default())
                .collect();
            if let Some(indices) = collection_indices(&names) {
                values = indices
                    .into_iter()
                    .map(|index| values[index].clone())
                    .collect();
            }
        }
    }
    values
}

fn filename_parameter_values<'a>(
    request: &'a Request<'_>,
    wanted: Option<&[u8]>,
    charset: bool,
) -> Vec<Value<'a>> {
    request
        .multipart_filename_parameters()
        .unwrap_or(&[])
        .iter()
        .filter(|item| wanted.is_none_or(|key| key.eq_ignore_ascii_case(item.field_name)))
        .filter(|item| charset || !item.language.is_empty())
        .map(|item| Value {
            key: Some(item.field_name),
            bytes: Cow::Borrowed(if charset {
                &item.charset
            } else {
                &item.language
            }),
        })
        .collect()
}

fn file_size_values<'a>(request: &'a Request<'_>, wanted: Option<&[u8]>) -> Vec<Value<'a>> {
    request
        .multipart_file_sizes()
        .unwrap_or(&[])
        .iter()
        .filter(|(name, _)| wanted.is_none_or(|key| key.eq_ignore_ascii_case(name)))
        .map(|(name, size)| Value {
            key: Some(name),
            bytes: Cow::Owned(size.to_string().into_bytes()),
        })
        .collect()
}

fn combined_argument_slices<'a>(request: &'a Request<'_>) -> Vec<&'a [Argument<'a>]> {
    request.combined_argument_slices()
}

fn combined_arguments_view<'a>(request: &'a Request<'_>) -> Vec<Value<'a>> {
    combined_argument_slices(request)
        .into_iter()
        .flat_map(arguments)
        .collect()
}

pub(crate) fn collection_indices(names: &[&[u8]]) -> Option<Vec<usize>> {
    crate::collection_order::indices(names)
}

fn header_indices(headers: &[Header<'_>]) -> Option<Vec<usize>> {
    collection_indices(&headers.iter().map(|header| header.name).collect::<Vec<_>>())
}

fn headers<'a>(headers: &[Header<'a>]) -> Vec<Value<'a>> {
    // The supplied native header dictionary is an implementation-specific
    // unordered multimap. Project its physical iteration order onto indices;
    // names and values remain attached to their original host-owned headers.
    let order = header_indices(headers).unwrap_or_else(|| (0..headers.len()).collect());
    order
        .into_iter()
        .map(|index| {
            let header = &headers[index];
            Value {
                key: Some(header.name),
                bytes: Cow::Borrowed(header.value),
            }
        })
        .collect()
}

fn header_names<'a>(headers: &[Header<'a>]) -> Vec<Value<'a>> {
    // The native name collections share the same dictionary iteration order
    // as the corresponding header-value collection. Preserve that order for
    // candidate evaluation while retaining the caller's original name bytes.
    let order = header_indices(headers).unwrap_or_else(|| (0..headers.len()).collect());
    order
        .into_iter()
        .map(|index| {
            let name = headers[index].name;
            Value {
                key: Some(name),
                bytes: Cow::Borrowed(name),
            }
        })
        .collect()
}

fn arguments<'a>(args: &[Argument<'a>]) -> Vec<Value<'a>> {
    args.iter()
        .map(|a| Value {
            key: Some(a.name),
            bytes: Cow::Borrowed(a.value),
        })
        .collect()
}
fn argument_names<'a>(args: &[Argument<'a>]) -> Vec<Value<'a>> {
    args.iter()
        .map(|a| Value {
            key: None,
            bytes: Cow::Borrowed(a.name),
        })
        .collect()
}
fn cookie_count(request: &Request<'_>) -> usize {
    CookieHeaders::new(request.headers()).iter().count()
}
fn cookie_values<'a>(request: &'a Request<'_>, wanted: Option<&[u8]>) -> Vec<Value<'a>> {
    CookieHeaders::new(request.headers())
        .iter()
        .filter(|cookie| wanted.is_none_or(|key| key.eq_ignore_ascii_case(cookie.name)))
        .map(|cookie| Value {
            key: Some(cookie.name),
            bytes: Cow::Borrowed(cookie.value),
        })
        .collect()
}
pub(crate) fn cookie_candidates<'a>(request: &'a Request<'_>) -> Vec<(&'a [u8], &'a [u8])> {
    CookieHeaders::new(request.headers())
        .iter()
        .map(|cookie| (cookie.name, cookie.value))
        .collect()
}
fn cookie_names<'a>(request: &'a Request<'_>) -> Vec<Value<'a>> {
    cookie_values(request, None)
        .into_iter()
        .map(|v| Value {
            key: None,
            bytes: Cow::Borrowed(v.key.unwrap_or_default()),
        })
        .collect()
}
fn count_value(count: usize) -> Value<'static> {
    Value {
        key: None,
        bytes: Cow::Owned(count.to_string().into_bytes()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ArgumentView;

    #[test]
    fn header_index_projection_handles_empty_and_repeated_names() {
        assert_eq!(collection_indices(&[]), Some(Vec::new()));
        assert_eq!(collection_indices(&[b"".as_slice()]), Some(vec![0]));

        let names = [b"Fruit".as_slice(), b"pear", b"fruit", b"Pear"];
        let indices = collection_indices(&names).expect("valid borrowed name slices");
        assert_eq!(indices.len(), names.len());
        let mut sorted = indices.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, [0, 1, 2, 3]);
        assert!(indices.contains(&0));
        assert!(indices.contains(&2));
    }

    #[test]
    fn headers_preserve_multiplicity_case_and_non_utf8_borrow() {
        let headers = [
            Header {
                name: b"X-Test",
                value: b"first",
            },
            Header {
                name: b"x-test",
                value: &[0xff, 0],
            },
        ];
        let req = Request::with_uri(b"GET", b"/").with_headers(&headers);
        let values = RequestVariables::request_header(&req, b"X-TEST");
        assert_eq!(values.len(), 2);
        assert_eq!(values[0].bytes.as_ref(), b"first");
        assert_eq!(values[1].bytes.as_ref(), &[0xff, 0]);
        assert!(matches!(values[1].bytes, Cow::Borrowed(_)));
    }

    #[test]
    fn whole_header_collections_group_case_insensitive_duplicates_stably() {
        let request_headers = [
            Header {
                name: b"X-Basket",
                value: b"Apple",
            },
            Header {
                name: b"X-Peach",
                value: b"Peach",
            },
            Header {
                name: b"x-basket",
                value: b"Pear",
            },
        ];
        let response_headers = [
            Header {
                name: b"X-Peach",
                value: b"Peach",
            },
            Header {
                name: b"X-Basket",
                value: b"Apple",
            },
            Header {
                name: b"x-basket",
                value: b"Pear",
            },
        ];
        let request = Request::with_uri(b"GET", b"/")
            .with_headers(&request_headers)
            .with_response_headers(&response_headers);

        let request_values = RequestVariables::resolve(&request, b"REQUEST_HEADERS").unwrap();
        assert_eq!(
            request_values
                .iter()
                .map(|v| v.bytes.as_ref())
                .collect::<Vec<_>>(),
            [b"Apple".as_slice(), b"Pear", b"Peach"]
        );
        assert_eq!(request_values[1].key, Some(&b"x-basket"[..]));

        let response_values = RequestVariables::resolve(&request, b"RESPONSE_HEADERS").unwrap();
        assert_eq!(
            response_values
                .iter()
                .map(|v| v.bytes.as_ref())
                .collect::<Vec<_>>(),
            [b"Peach".as_slice(), b"Apple", b"Pear"]
        );
        assert_eq!(response_values[2].key, Some(&b"x-basket"[..]));
        assert_eq!(request.headers(), &request_headers);
        assert_eq!(request.response_headers(), Some(&response_headers[..]));
    }

    #[test]
    fn whole_header_collection_projects_native_unordered_multimap_iteration() {
        let headers = [
            Header {
                name: b"X-Apple",
                value: b"Apple",
            },
            Header {
                name: b"X-Peach",
                value: b"Peach",
            },
            Header {
                name: b"X-Req",
                value: b"Pear",
            },
            Header {
                name: b"X-Basket",
                value: b"Plum",
            },
            Header {
                name: b"X-Peach",
                value: b"Apricot",
            },
            Header {
                name: b"X-Apple",
                value: b"Cherry",
            },
            Header {
                name: b"X-Req",
                value: b"Mango",
            },
            Header {
                name: b"X-Basket",
                value: b"Orange",
            },
        ];
        let request = Request::with_uri(b"GET", b"/").with_headers(&headers);
        let values = RequestVariables::resolve(&request, b"REQUEST_HEADERS").unwrap();
        assert_eq!(
            values
                .iter()
                .map(|value| value.bytes.as_ref())
                .collect::<Vec<_>>(),
            [
                b"Apple".as_slice(),
                b"Cherry",
                b"Peach",
                b"Apricot",
                b"Plum",
                b"Orange",
                b"Pear",
                b"Mango"
            ]
        );
    }

    #[test]
    fn distinguishes_absent_from_empty_and_counts_entries() {
        let absent = Request::with_uri(b"GET", b"/");
        assert_eq!(
            RequestVariables::resolve(&absent, b"RESPONSE_HEADERS"),
            None
        );
        let empty = absent.with_response_headers(&[]);
        assert_eq!(
            RequestVariables::resolve(&empty, b"RESPONSE_HEADERS")
                .unwrap()
                .len(),
            0
        );
        assert_eq!(
            RequestVariables::resolve(&empty, b"RESPONSE_HEADERS_COUNT").unwrap()[0]
                .bytes
                .as_ref(),
            b"0"
        );
        let args = [
            Argument {
                name: b"q",
                value: b"",
            },
            Argument {
                name: b"q",
                value: b"x",
            },
        ];
        let req = Request::with_uri(b"GET", b"/").with_arguments(&args);
        assert_eq!(
            RequestVariables::resolve(&req, b"ARGS_COUNT").unwrap()[0]
                .bytes
                .as_ref(),
            b"2"
        );
        assert_eq!(RequestVariables::argument(&req, b"Q").len(), 2);
    }

    #[test]
    fn scalar_selectors_are_case_insensitive_and_byte_preserving() {
        let req = Request::with_uri(&[0xff], &[b'/', 0xfe]);
        let value = RequestVariables::resolve(&req, b"request_method").unwrap();
        assert_eq!(value[0].bytes.as_ref(), &[0xff]);
        assert_eq!(
            RequestVariables::resolve(&req, b"QUERY_STRING").unwrap()[0]
                .bytes
                .as_ref(),
            b""
        );
    }

    #[test]
    fn processor_error_variable_is_a_distinct_supported_scalar() {
        let req = Request::new("POST");
        let value = RequestVariables::resolve(&req, b"reqbody_processor_error").unwrap();
        assert_eq!(value.len(), 1);
        assert_eq!(value[0].bytes.as_ref(), b"");
        assert!(supports_name("REQBODY_PROCESSOR_ERROR"));
    }

    #[test]
    fn keyed_collections_preserve_all_matching_occurrences() {
        let headers = [
            Header {
                name: b"X-Key",
                value: &[0xff],
            },
            Header {
                name: b"x-key",
                value: b"second",
            },
        ];
        let args = [
            Argument {
                name: b"item",
                value: b"a",
            },
            Argument {
                name: b"ITEM",
                value: b"b",
            },
        ];
        let request = Request::with_uri(b"GET", b"/")
            .with_headers(&headers)
            .with_arguments(&args);
        let header_values = RequestVariables::resolve(&request, b"request_headers:X-KEY").unwrap();
        assert_eq!(header_values.len(), 2);
        assert_eq!(header_values[0].bytes.as_ref(), &[0xff]);
        assert_eq!(header_values[1].bytes.as_ref(), b"second");
        assert!(matches!(header_values[0].bytes, Cow::Borrowed(_)));
        let argument_values = RequestVariables::resolve(&request, b"ARGS:item").unwrap();
        assert_eq!(argument_values.len(), 2);
        assert_eq!(argument_values[0].bytes.as_ref(), b"a");
        assert_eq!(argument_values[1].bytes.as_ref(), b"b");
        assert_eq!(
            RequestVariables::resolve(&request, b"ARGS_MISSING:item"),
            None
        );
    }

    #[test]
    fn aggregate_arguments_merge_query_then_form_without_flattening_sources() {
        let query = [
            Argument {
                name: b"same",
                value: b"q1",
            },
            Argument {
                name: b"query-only",
                value: b"",
            },
        ];
        let form = [
            Argument {
                name: b"same",
                value: b"f1",
            },
            Argument {
                name: b"form-only",
                value: b"f2",
            },
        ];
        let request =
            Request::with_uri(b"POST", b"/").with_argument_sources(Some(&query), Some(&form));
        assert!(request.arguments().is_empty());
        let all = RequestVariables::resolve(&request, b"ARGS").unwrap();
        assert_eq!(
            all.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
            [b"q1".as_slice(), b"", b"f1", b"f2"]
        );
        let names = RequestVariables::resolve(&request, b"ARGS_NAMES").unwrap();
        assert_eq!(
            names.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
            [b"same".as_slice(), b"query-only", b"same", b"form-only"]
        );
        assert_eq!(
            RequestVariables::resolve(&request, b"ARGS_COUNT").unwrap()[0]
                .bytes
                .as_ref(),
            b"4"
        );
        let keyed = RequestVariables::resolve(&request, b"ARGS:same").unwrap();
        assert_eq!(
            keyed.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
            [b"q1".as_slice(), b"f1"]
        );
        assert!(keyed.iter().all(|v| matches!(v.bytes, Cow::Borrowed(_))));
    }

    #[test]
    fn source_aware_arguments_distinguish_empty_and_missing_sources() {
        let empty_query = Request::with_uri(b"GET", b"/").with_argument_sources(Some(&[]), None);
        assert_eq!(
            RequestVariables::resolve(&empty_query, b"ARGS")
                .unwrap()
                .len(),
            0
        );
        assert_eq!(
            RequestVariables::resolve(&empty_query, b"ARGS_COUNT").unwrap()[0]
                .bytes
                .as_ref(),
            b"0"
        );
        let both_empty =
            Request::with_uri(b"GET", b"/").with_argument_sources(Some(&[]), Some(&[]));
        assert_eq!(
            both_empty.argument_view(),
            ArgumentView::Combined {
                query: &[],
                form: &[]
            }
        );
        assert_eq!(
            RequestVariables::resolve(&both_empty, b"ARGS_NAMES")
                .unwrap()
                .len(),
            0
        );
        let legacy = Request::with_uri(b"GET", b"/").with_arguments(&[]);
        assert_eq!(
            RequestVariables::resolve(&legacy, b"ARGS_COUNT").unwrap()[0]
                .bytes
                .as_ref(),
            b"0"
        );
    }

    #[test]
    fn get_and_post_argument_families_are_source_specific() {
        let query = [
            Argument {
                name: b"shared",
                value: b"",
            },
            Argument {
                name: b"q",
                value: b"v",
            },
        ];
        let form = [Argument {
            name: b"shared",
            value: b"body",
        }];
        let req = Request::with_uri(b"POST", b"/").with_argument_sources(Some(&query), Some(&form));
        let got = RequestVariables::resolve(&req, b"ARGS_GET").unwrap();
        assert_eq!(
            got.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
            [b"".as_slice(), b"v"]
        );
        let got = RequestVariables::resolve(&req, b"ARGS_POST").unwrap();
        assert_eq!(
            got.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
            [b"body".as_slice()]
        );
        assert_eq!(
            RequestVariables::resolve(&req, b"ARGS_GET:SHARED").unwrap()[0]
                .bytes
                .as_ref(),
            b""
        );
        assert_eq!(
            RequestVariables::resolve(&req, b"ARGS_POST:shared").unwrap()[0]
                .bytes
                .as_ref(),
            b"body"
        );
        assert_eq!(
            RequestVariables::resolve(&req, b"ARGS_GET_COUNT").unwrap()[0]
                .bytes
                .as_ref(),
            b"2"
        );
        assert_eq!(
            RequestVariables::resolve(&req, b"ARGS_POST_NAMES").unwrap()[0]
                .bytes
                .as_ref(),
            b"shared"
        );
    }

    #[test]
    fn cookies_are_borrowed_ordered_and_distinguish_empty_values() {
        let headers = [Header {
            name: b"Cookie",
            value: b"a=; b=two; a=three",
        }];
        let req = Request::with_uri(b"GET", b"/").with_headers(&headers);
        let values = RequestVariables::resolve(&req, b"REQUEST_COOKIES").unwrap();
        assert_eq!(
            values.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
            [b"".as_slice(), b"two", b"three"]
        );
        assert_eq!(
            RequestVariables::resolve(&req, b"REQUEST_COOKIES:a")
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            RequestVariables::resolve(&req, b"REQUEST_COOKIES_NAMES")
                .unwrap()
                .len(),
            3
        );
        assert_eq!(
            RequestVariables::resolve(&req, b"REQUEST_COOKIES_COUNT").unwrap()[0]
                .bytes
                .as_ref(),
            b"3"
        );
        assert!(values.iter().all(|v| matches!(v.bytes, Cow::Borrowed(_))));
    }

    #[test]
    fn uploaded_metadata_is_borrowed_ordered_and_distinguishes_field_from_filename() {
        use crate::UploadMetadata;
        let files = [
            UploadMetadata {
                field_name: b"upload",
                file_name: b"client-a.txt",
            },
            UploadMetadata {
                field_name: b"other",
                file_name: &[0xff, b'x'],
            },
            UploadMetadata {
                field_name: b"upload",
                file_name: b"client-b.txt",
            },
        ];
        let request = Request::with_uri(b"POST", b"/").with_upload_metadata(&files);
        let values = RequestVariables::resolve(&request, b"FILES").unwrap();
        assert_eq!(
            values.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
            [b"client-a.txt".as_slice(), &[0xff, b'x'], b"client-b.txt"]
        );
        assert_eq!(
            values.iter().map(|v| v.key.unwrap()).collect::<Vec<_>>(),
            [b"upload".as_slice(), b"other", b"upload"]
        );
        assert!(values.iter().all(|v| matches!(v.bytes, Cow::Borrowed(_))));
        assert_eq!(
            RequestVariables::resolve(&request, b"FILES:upload")
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            RequestVariables::resolve(&request, b"FILES_NAMES")
                .unwrap()
                .iter()
                .map(|v| v.bytes.as_ref())
                .collect::<Vec<_>>(),
            [b"upload".as_slice(), b"other", b"upload"]
        );
        let absent = Request::with_uri(b"POST", b"/");
        assert_eq!(RequestVariables::resolve(&absent, b"FILES"), Some(vec![]));
    }

    #[test]
    fn files_combined_size_is_numeric_and_sums_multipart_file_bytes() {
        let sizes = [
            (b"upload".to_vec(), 4),
            (b"empty".to_vec(), 0),
            (b"upload".to_vec(), 7),
        ];
        let request = Request::with_uri(b"POST", b"/").with_multipart_file_sizes(&sizes);
        assert_eq!(
            RequestVariables::resolve(&request, b"FILES_COMBINED_SIZE").unwrap()[0]
                .bytes
                .as_ref(),
            b"11"
        );
        let absent = Request::with_uri(b"POST", b"/");
        assert_eq!(
            RequestVariables::resolve(&absent, b"FILES_COMBINED_SIZE").unwrap()[0]
                .bytes
                .as_ref(),
            b""
        );
    }

    #[test]
    fn auth_type_projects_only_authorization_scheme() {
        let headers = [Header {
            name: b"Authorization",
            value: b"Basic synthetic-placeholder",
        }];
        let request = Request::with_uri(b"GET", b"/").with_headers(&headers);
        assert_eq!(
            RequestVariables::resolve(&request, b"AUTH_TYPE").unwrap()[0]
                .bytes
                .as_ref(),
            b"Basic"
        );
        let absent = Request::with_uri(b"GET", b"/");
        assert_eq!(
            RequestVariables::resolve(&absent, b"AUTH_TYPE").unwrap()[0]
                .bytes
                .as_ref(),
            b""
        );
        let unknown = [Header {
            name: b"Authorization",
            value: b"NovelScheme synthetic-placeholder",
        }];
        let request = Request::with_uri(b"GET", b"/").with_headers(&unknown);
        assert_eq!(
            RequestVariables::resolve(&request, b"AUTH_TYPE").unwrap()[0]
                .bytes
                .as_ref(),
            b"NovelScheme"
        );
    }
}
