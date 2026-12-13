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
            args.extend(decode_pairs(&request.body));
            let names_only = matches!(
                variable,
                BuiltinVariable::ArgsNames | BuiltinVariable::ArgsGetNames
            );
            let get_only = matches!(
                variable,
                BuiltinVariable::ArgsGet | BuiltinVariable::ArgsGetNames
            );
            args.into_iter()
                .filter(|(k, _)| !get_only || k.first() != Some(&b'!'))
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
}
