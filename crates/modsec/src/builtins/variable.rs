//! Built-in request variables and ordered argument decoding.
//!
//! Collection order and duplicate values are intentionally retained.

use std::borrow::Cow;

use crate::input::{Bytes, RequestInput, ResponseInput};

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
    /// Request header names.
    RequestHeadersNames,
    /// Cookie values parsed from the Cookie request header.
    RequestCookies,
    /// Cookie names parsed from the Cookie request header.
    RequestCookiesNames,
    /// Request path without query bytes.
    RequestFilename,
    /// Basename of the request path.
    RequestBasename,
    /// Request body byte length as decimal.
    RequestBodyLength,
    /// Request protocol bytes.
    RequestProtocol,
    /// Response headers.
    ResponseHeaders,
    /// Response header names.
    ResponseHeadersNames,
    /// Response body bytes.
    ResponseBody,
    /// Response status as decimal.
    ResponseStatus,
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
            let mut args = request.query().map(decode_pairs).unwrap_or_default();
            let get_only = matches!(
                variable,
                BuiltinVariable::ArgsGet | BuiltinVariable::ArgsGetNames
            );
            if !get_only {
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
        BuiltinVariable::RequestHeadersNames => request
            .headers
            .iter()
            .map(|h| VariableValue {
                name: Cow::Borrowed(&h.name),
                value: Cow::Borrowed(&h.name),
            })
            .collect(),
        BuiltinVariable::RequestCookies | BuiltinVariable::RequestCookiesNames => {
            let names = variable == BuiltinVariable::RequestCookiesNames;
            request
                .headers
                .iter()
                .filter(|h| h.name.eq_ignore_ascii_case(b"cookie"))
                .flat_map(|h| {
                    h.value.split(|b| *b == b';').filter_map(|part| {
                        let part = part.strip_prefix(b" ").unwrap_or(part);
                        if part.is_empty() {
                            return None;
                        }
                        let at = part.iter().position(|b| *b == b'=').unwrap_or(part.len());
                        let key = part[..at].to_vec();
                        let val = part
                            .get(at.saturating_add(usize::from(at < part.len()))..)
                            .unwrap_or_default()
                            .to_vec();
                        Some(VariableValue {
                            name: Cow::Owned(key.clone()),
                            value: Cow::Owned(if names { key } else { val }),
                        })
                    })
                })
                .collect()
        }
        BuiltinVariable::RequestFilename => scalar(request.path().to_vec()),
        BuiltinVariable::RequestBasename => scalar(request.filename().to_vec()),
        BuiltinVariable::RequestBodyLength => scalar(request.body.len().to_string().into_bytes()),
        BuiltinVariable::RequestProtocol => {
            if request.protocol.is_empty() {
                Vec::new()
            } else {
                scalar(request.protocol.to_vec())
            }
        }
        // Response values are resolved by `resolve_response`.
        BuiltinVariable::ResponseHeaders
        | BuiltinVariable::ResponseHeadersNames
        | BuiltinVariable::ResponseBody
        | BuiltinVariable::ResponseStatus => Vec::new(),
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

fn scalar(value: Vec<u8>) -> Vec<VariableValue<'static>> {
    vec![VariableValue {
        name: Cow::Borrowed(b""),
        value: Cow::Owned(value),
    }]
}

/// Resolves response variables, applying the same ordered target selection as [`resolve`].
pub fn resolve_response<'a>(
    variable: BuiltinVariable,
    response: &'a ResponseInput<'a>,
    selection: &TargetSelection,
) -> Vec<VariableValue<'a>> {
    let values = match variable {
        BuiltinVariable::ResponseHeaders => response
            .headers
            .iter()
            .map(|h| VariableValue {
                name: Cow::Borrowed(&h.name),
                value: Cow::Borrowed(&h.value),
            })
            .collect(),
        BuiltinVariable::ResponseHeadersNames => response
            .headers
            .iter()
            .map(|h| VariableValue {
                name: Cow::Borrowed(&h.name),
                value: Cow::Borrowed(&h.name),
            })
            .collect(),
        BuiltinVariable::ResponseBody => scalar(response.body.to_vec()),
        BuiltinVariable::ResponseStatus => response
            .status
            .map(|s| scalar(s.to_string().into_bytes()))
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    select(values, selection)
}

fn select<'a>(
    mut values: Vec<VariableValue<'a>>,
    selection: &TargetSelection,
) -> Vec<VariableValue<'a>> {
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
    fn get_arguments_exclude_body_and_keep_bang_names() {
        let request = RequestInput::borrowed(b"POST", b"/x?!key=query", b"body=posted");
        let selection = TargetSelection::default();
        let get = resolve(BuiltinVariable::ArgsGet, &request, &selection);
        assert_eq!(get.len(), 1);
        assert_eq!(get[0].name.as_ref(), b"!key");
        let all = resolve(BuiltinVariable::Args, &request, &selection);
        assert_eq!(
            all.iter().map(|v| v.name.as_ref()).collect::<Vec<_>>(),
            [b"!key".as_slice(), b"body"]
        );
    }

    #[test]
    fn cookies_are_case_insensitive_and_response_missing_is_typed_empty() {
        use crate::input::{Header, ResponseInput};
        let mut request = RequestInput::borrowed(b"GET", b"/", b"");
        request
            .headers
            .push(Header::borrowed(b"cOoKiE", b"a=1; b=two"));
        let cookies = resolve(
            BuiltinVariable::RequestCookies,
            &request,
            &TargetSelection::default(),
        );
        assert_eq!(
            cookies.iter().map(|v| v.value.as_ref()).collect::<Vec<_>>(),
            [b"1".as_slice(), b"two"]
        );
        let response = ResponseInput::default();
        assert!(
            resolve_response(
                BuiltinVariable::ResponseStatus,
                &response,
                &TargetSelection::default()
            )
            .is_empty()
        );
    }
}
