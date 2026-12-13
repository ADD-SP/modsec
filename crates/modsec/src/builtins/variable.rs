//! Built-in request variables and ordered argument decoding.
//!
//! Collection order and duplicate values are intentionally retained.

use std::borrow::Cow;

use crate::input::{Bytes, RequestInput};

/// One resolved collection value. Names and values are bytes, not assumed UTF-8.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariableValue<'a> {
    /// Collection key (empty for scalar values).
    pub name: Bytes<'a>,
    /// Value bytes.
    pub value: Bytes<'a>,
}

/// Decodes application/x-www-form-urlencoded escaping without UTF-8 conversion.
/// Invalid percent triplets are copied literally.
pub fn form_decode(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        match input[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < input.len() => match (hex(input[i + 1]), hex(input[i + 2])) {
                (Some(a), Some(b)) => {
                    out.push(a * 16 + b);
                    i += 3;
                }
                _ => {
                    out.push(input[i]);
                    i += 1;
                }
            },
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    out
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Parses ordered query/form pairs; keys without `=` map to an empty value.
pub fn decode_pairs(input: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    input
        .split(|b| *b == b'&')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let split = part.iter().position(|b| *b == b'=').unwrap_or(part.len());
            let value_start = split.saturating_add(usize::from(split < part.len()));
            (
                form_decode(&part[..split]),
                form_decode(&part[value_start..]),
            )
        })
        .collect()
}

fn is_active_form_body(request: &RequestInput<'_>) -> bool {
    request.method.eq_ignore_ascii_case(b"POST")
        && request.headers.iter().any(|header| {
            header.name.eq_ignore_ascii_case(b"content-type")
                && header
                    .value
                    .split(|byte| *byte == b';')
                    .next()
                    .is_some_and(|media_type| {
                        media_type
                            .iter()
                            .copied()
                            .map(|byte| byte.to_ascii_lowercase())
                            .eq(b"application/x-www-form-urlencoded".iter().copied())
                    })
        })
}

/// Variables supported directly by this input module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltinVariable {
    Args,
    ArgsNames,
    ArgsGet,
    ArgsGetNames,
    QueryString,
    RequestUri,
    RequestMethod,
    RequestBody,
    RequestHeaders,
    /// Request cookies parsed from Cookie headers.
    RequestCookies,
    /// Request URI path without query or fragment.
    RequestFilename,
    /// Final path component of the request URI.
    RequestBasename,
    /// Byte length of the supplied request body.
    RequestLength,
    /// Request protocol token supplied by the host.
    RequestProtocol,
    /// Response headers in original order.
    ResponseHeaders,
    /// Response cookies parsed from Set-Cookie headers.
    ResponseCookies,
    /// Response body length.
    ResponseLength,
    /// Response protocol token supplied by the host.
    ResponseProtocol,
}

/// Target selection controls, matching SecRule target exclusions and limits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TargetSelection {
    /// Exclude exact collection names (bytewise, case sensitive).
    pub excluded_names: Vec<Vec<u8>>,
    /// Exclude exact values by collection key and value.
    pub excluded_pairs: Vec<(Vec<u8>, Vec<u8>)>,
    /// Maximum number of values to return, in original order.
    pub count: Option<usize>,
}

/// Resolves a supported built-in variable against request inputs.
pub fn resolve<'a>(
    variable: BuiltinVariable,
    request: &'a RequestInput<'a>,
    selection: &TargetSelection,
) -> Vec<VariableValue<'a>> {
    let mut values = match variable {
        BuiltinVariable::Args
        | BuiltinVariable::ArgsGet
        | BuiltinVariable::ArgsNames
        | BuiltinVariable::ArgsGetNames => {
            let get_only = matches!(
                variable,
                BuiltinVariable::ArgsGet | BuiltinVariable::ArgsGetNames
            );
            let mut args = request.query().map(decode_pairs).unwrap_or_default();
            if !get_only && is_active_form_body(request) {
                args.extend(decode_pairs(&request.body));
            }
            let names_only = matches!(
                variable,
                BuiltinVariable::ArgsNames | BuiltinVariable::ArgsGetNames
            );
            args.into_iter()
                .map(|(k, v)| VariableValue {
                    name: Cow::Owned(k.clone()),
                    value: Cow::Owned(if names_only { k } else { v }),
                })
                .collect()
        }
        BuiltinVariable::QueryString => request
            .query()
            .map(|q| {
                vec![VariableValue {
                    name: Cow::Borrowed(b""),
                    value: Cow::Borrowed(q),
                }]
            })
            .unwrap_or_default(),
        BuiltinVariable::RequestUri => vec![VariableValue {
            name: Cow::Borrowed(b""),
            value: Cow::Borrowed(&request.uri),
        }],
        BuiltinVariable::RequestMethod => vec![VariableValue {
            name: Cow::Borrowed(b""),
            value: Cow::Borrowed(&request.method),
        }],
        BuiltinVariable::RequestBody => vec![VariableValue {
            name: Cow::Borrowed(b""),
            value: Cow::Borrowed(&request.body),
        }],
        BuiltinVariable::RequestHeaders => request
            .headers
            .iter()
            .map(|h| VariableValue {
                name: Cow::Borrowed(&h.name),
                value: Cow::Borrowed(&h.value),
            })
            .collect(),
        BuiltinVariable::RequestCookies => parse_cookies(&request.headers, b"cookie"),
        BuiltinVariable::RequestFilename => scalar(request.path()),
        BuiltinVariable::RequestBasename => scalar(
            request
                .path()
                .rsplit(|b| *b == b'/')
                .next()
                .unwrap_or_default(),
        ),
        BuiltinVariable::RequestLength => scalar(request.body.len().to_string().as_bytes()),
        BuiltinVariable::RequestProtocol => optional_scalar(&request.protocol),
        BuiltinVariable::ResponseHeaders
        | BuiltinVariable::ResponseCookies
        | BuiltinVariable::ResponseLength
        | BuiltinVariable::ResponseProtocol => Vec::new(),
    };
    values.retain(|v| {
        !selection
            .excluded_names
            .iter()
            .any(|n| n == v.name.as_ref())
            && !selection
                .excluded_pairs
                .iter()
                .any(|(n, x)| n == v.name.as_ref() && x == v.value.as_ref())
    });
    if let Some(count) = selection.count {
        values.truncate(count);
    }
    values
}

fn scalar(value: &[u8]) -> Vec<VariableValue<'static>> {
    vec![VariableValue {
        name: Cow::Owned(Vec::new()),
        value: Cow::Owned(value.to_vec()),
    }]
}

fn optional_scalar(value: &[u8]) -> Vec<VariableValue<'static>> {
    if value.is_empty() {
        Vec::new()
    } else {
        scalar(value)
    }
}

fn parse_cookies(
    headers: &[crate::input::Header<'_>],
    header_name: &[u8],
) -> Vec<VariableValue<'static>> {
    headers
        .iter()
        .filter(|h| h.name.eq_ignore_ascii_case(header_name))
        .flat_map(|h| {
            let is_set_cookie = header_name.eq_ignore_ascii_case(b"set-cookie");
            h.value
                .split(|b| *b == b';')
                .take(if is_set_cookie { 1 } else { usize::MAX })
                .filter_map(|part| {
                    let part = trim_ascii(part);
                    let at = part.iter().position(|b| *b == b'=')?;
                    Some(VariableValue {
                        name: Cow::Owned(trim_ascii(&part[..at]).to_vec()),
                        value: Cow::Owned(trim_ascii(&part[at + 1..]).to_vec()),
                    })
                })
        })
        .collect()
}

fn trim_ascii(mut value: &[u8]) -> &[u8] {
    while value.first().is_some_and(u8::is_ascii_whitespace) {
        value = &value[1..];
    }
    while value.last().is_some_and(u8::is_ascii_whitespace) {
        value = &value[..value.len() - 1];
    }
    value
}

/// Resolve response-side variables with the same selection semantics as [`resolve`].
pub fn resolve_response<'a>(
    variable: BuiltinVariable,
    response: &'a crate::input::ResponseInput<'a>,
    selection: &TargetSelection,
) -> Vec<VariableValue<'a>> {
    let mut values = match variable {
        BuiltinVariable::ResponseHeaders => response
            .headers
            .iter()
            .map(|h| VariableValue {
                name: Cow::Borrowed(&h.name),
                value: Cow::Borrowed(&h.value),
            })
            .collect(),
        BuiltinVariable::ResponseCookies => parse_cookies(&response.headers, b"set-cookie"),
        BuiltinVariable::ResponseLength => scalar(response.body.len().to_string().as_bytes()),
        BuiltinVariable::ResponseProtocol => optional_scalar(&response.protocol),
        _ => Vec::new(),
    };
    values.retain(|v| {
        !selection
            .excluded_names
            .iter()
            .any(|n| n == v.name.as_ref())
            && !selection
                .excluded_pairs
                .iter()
                .any(|(n, x)| n == v.name.as_ref() && x == v.value.as_ref())
    });
    if let Some(count) = selection.count {
        values.truncate(count);
    }
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_binary_and_malformed_escape_safely() {
        assert_eq!(form_decode(b"a+b%00%ff%Q1%"), b"a b\0\xff%Q1%");
    }

    #[test]
    fn preserves_duplicates_order_and_applies_exclusion_then_count() {
        let request = RequestInput::borrowed(b"GET", b"/p?a=1&a=2&skip=x", b"b=3");
        let selection = TargetSelection {
            excluded_names: vec![b"skip".to_vec()],
            excluded_pairs: vec![],
            count: Some(2),
        };
        let result = resolve(BuiltinVariable::Args, &request, &selection);
        assert_eq!(
            result.iter().map(|v| v.value.as_ref()).collect::<Vec<_>>(),
            [b"1".as_slice(), b"2".as_slice()]
        );
    }

    #[test]
    fn query_and_request_target_keep_raw_bytes() {
        let request = RequestInput::borrowed(b"G\xff", b"/x%ff?k=%ff", b"");
        assert_eq!(request.path(), b"/x%ff");
        assert_eq!(
            resolve(
                BuiltinVariable::QueryString,
                &request,
                &TargetSelection::default()
            )[0]
            .value
            .as_ref(),
            b"k=%ff"
        );
    }

    #[test]
    fn args_get_keeps_bang_names_and_never_includes_body() {
        let request = RequestInput::borrowed(b"POST", b"/?a=one&!secret=x", b"body=yes");
        let result = resolve(
            BuiltinVariable::ArgsGet,
            &request,
            &TargetSelection::default(),
        );
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].name.as_ref(), b"a");
        assert_eq!(result[0].value.as_ref(), b"one");
        assert_eq!(result[1].name.as_ref(), b"!secret");
    }

    #[test]
    fn post_body_is_only_parsed_as_active_urlencoded_form() {
        let mut request = RequestInput::borrowed(b"POST", b"/?q=1", b"x=2");
        assert_eq!(
            resolve(BuiltinVariable::Args, &request, &TargetSelection::default()).len(),
            1
        );
        request.headers.push(crate::input::Header::borrowed(
            b"Content-Type",
            b"Application/X-Www-Form-Urlencoded; charset=utf-8",
        ));
        assert_eq!(
            resolve(BuiltinVariable::Args, &request, &TargetSelection::default())
                .iter()
                .map(|value| value.name.as_ref())
                .collect::<Vec<_>>(),
            [b"q".as_slice(), b"x"]
        );
    }

    #[test]
    fn resolves_protocol_lengths_and_missing_scalars() {
        let mut request = RequestInput::borrowed(b"GET", b"/dir/file?q=1", b"abc");
        request.protocol = Cow::Borrowed(b"HTTP/1.1");
        assert_eq!(
            resolve(
                BuiltinVariable::RequestBasename,
                &request,
                &TargetSelection::default()
            )[0]
            .value
            .as_ref(),
            b"file"
        );
        assert_eq!(
            resolve(
                BuiltinVariable::RequestLength,
                &request,
                &TargetSelection::default()
            )[0]
            .value
            .as_ref(),
            b"3"
        );
        assert_eq!(
            resolve(
                BuiltinVariable::RequestProtocol,
                &request,
                &TargetSelection::default()
            )[0]
            .value
            .as_ref(),
            b"HTTP/1.1"
        );
        let empty = RequestInput::default();
        assert!(
            resolve(
                BuiltinVariable::RequestProtocol,
                &empty,
                &TargetSelection::default()
            )
            .is_empty()
        );
    }

    #[test]
    fn cookies_are_case_insensitive_and_response_length_is_available() {
        let mut request = RequestInput::default();
        request
            .headers
            .push(crate::input::Header::borrowed(b"cOoKiE", b"a=1; b=two"));
        let cookies = resolve(
            BuiltinVariable::RequestCookies,
            &request,
            &TargetSelection::default(),
        );
        assert_eq!(
            cookies.iter().map(|v| v.name.as_ref()).collect::<Vec<_>>(),
            [b"a".as_slice(), b"b"]
        );
        let response = crate::input::ResponseInput {
            headers: vec![crate::input::Header::borrowed(
                b"sEt-CoOkIe",
                b"sid=abc; Path=/; HttpOnly",
            )],
            body: Cow::Borrowed(b"data"),
            ..crate::input::ResponseInput::default()
        };
        assert_eq!(
            resolve_response(
                BuiltinVariable::ResponseLength,
                &response,
                &TargetSelection::default()
            )[0]
            .value
            .as_ref(),
            b"4"
        );
        let response_cookies = resolve_response(
            BuiltinVariable::ResponseCookies,
            &response,
            &TargetSelection::default(),
        );
        assert_eq!(response_cookies.len(), 1);
        assert_eq!(response_cookies[0].name.as_ref(), b"sid");
        assert_eq!(response_cookies[0].value.as_ref(), b"abc");
    }
}
