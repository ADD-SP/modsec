//! Byte-preserving resolution of common request variables.
//!
//! Results borrow directly from the request. A missing collection is `None`;
//! a present collection with no members is `Some` containing an empty slice.

use crate::{Argument, Header, Request};
use std::borrow::Cow;

/// A resolved variable instance. Values are byte strings and may not be UTF-8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Value<'a> {
    /// Variable key (for example a header or argument name), when applicable.
    pub key: Option<&'a [u8]>,
    /// Borrowed variable value.
    pub bytes: Cow<'a, [u8]>,
}

/// Resolve supported request variables without copying or text decoding.
///
/// Collection member order and multiplicity are retained. Names are matched
/// ASCII-case-insensitively where HTTP header semantics require it; returned
/// names and values retain their original spelling and bytes.
pub struct RequestVariables;

impl RequestVariables {
    /// Resolve a scalar or collection selector. `None` means unsupported or
    /// absent input; `Some(&[])` means a supported, present empty collection.
    pub fn resolve<'a>(request: &'a Request<'_>, selector: &[u8]) -> Option<Vec<Value<'a>>> {
        // ModSecurity dictionary variables accept a key after `:`. Keep the
        // key bytes untouched: only the variable family is case-insensitive.
        if let Some(colon) = selector.iter().position(|byte| *byte == b':') {
            let (family, key) = (&selector[..colon], &selector[colon + 1..]);
            if family.eq_ignore_ascii_case(b"REQUEST_HEADERS") {
                return Some(Self::request_header(request, key));
            }
            if family.eq_ignore_ascii_case(b"ARGS") {
                return Some(Self::argument(request, key));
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
            b"REQUEST_METHOD" => one(request.method()),
            b"REQUEST_URI" | b"REQUEST_URI_RAW" => one(request.uri()),
            b"REQUEST_URI_PATH" | b"REQUEST_FILENAME" => request.uri_path().and_then(one),
            b"QUERY_STRING" => request.uri_query().and_then(one),
            b"REQUEST_HEADERS" => Some(headers(request.headers())),
            b"REQUEST_HEADERS_NAMES" => Some(
                request
                    .headers()
                    .iter()
                    .map(|h| Value {
                        key: None,
                        bytes: Cow::Borrowed(h.name),
                    })
                    .collect(),
            ),
            b"REQUEST_HEADERS_COUNT" => Some(vec![count_value(request.headers().len())]),
            b"ARGS" => Some(arguments(request.arguments())),
            b"ARGS_NAMES" => Some(
                request
                    .arguments()
                    .iter()
                    .map(|a| Value {
                        key: None,
                        bytes: Cow::Borrowed(a.name),
                    })
                    .collect(),
            ),
            b"ARGS_COUNT" => Some(vec![count_value(request.arguments().len())]),
            b"REQUEST_BODY" => request.request_body().and_then(one),
            b"RESPONSE_BODY" => request.response_body().and_then(one),
            b"RESPONSE_HEADERS" => request.response_headers().map(headers),
            b"RESPONSE_HEADERS_NAMES" => request.response_headers().map(|hs| {
                hs.iter()
                    .map(|h| Value {
                        key: None,
                        bytes: Cow::Borrowed(h.name),
                    })
                    .collect()
            }),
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

    /// Resolve every occurrence of an argument, preserving order and duplicates.
    pub fn argument<'a>(request: &'a Request<'_>, wanted: &[u8]) -> Vec<Value<'a>> {
        request
            .arguments()
            .iter()
            .filter(|a| a.name.eq_ignore_ascii_case(wanted))
            .map(|a| Value {
                key: Some(a.name),
                bytes: Cow::Borrowed(a.value),
            })
            .collect()
    }
}

fn headers<'a>(headers: &[Header<'a>]) -> Vec<Value<'a>> {
    headers
        .iter()
        .map(|h| Value {
            key: Some(h.name),
            bytes: Cow::Borrowed(h.value),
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
fn count_value(count: usize) -> Value<'static> {
    Value {
        key: None,
        bytes: Cow::Owned(count.to_string().into_bytes()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(RequestVariables::resolve(&req, b"QUERY_STRING"), None);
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
}
