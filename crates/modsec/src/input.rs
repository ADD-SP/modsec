//! Byte-preserving request and response input storage.
//!
//! Request/response inputs deliberately retain their original bytes.

use std::borrow::Cow;

/// Input bytes, borrowed where possible and owned when the caller needs to move data in.
pub type Bytes<'a> = Cow<'a, [u8]>;

/// A single header field; repeated names and original ordering are preserved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header<'a> {
    /// Header name as received.
    pub name: Bytes<'a>,
    /// Header value as received.
    pub value: Bytes<'a>,
}

impl<'a> Header<'a> {
    /// Creates a header borrowing both byte slices.
    pub fn borrowed(name: &'a [u8], value: &'a [u8]) -> Self {
        Self {
            name: Cow::Borrowed(name),
            value: Cow::Borrowed(value),
        }
    }

    /// Creates a header from owned byte vectors without another copy.
    pub fn owned(name: Vec<u8>, value: Vec<u8>) -> Header<'static> {
        Header {
            name: Cow::Owned(name),
            value: Cow::Owned(value),
        }
    }
}

/// Request data retained for the lifetime of a transaction.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RequestInput<'a> {
    /// Request method bytes.
    pub method: Bytes<'a>,
    /// Request target bytes, including its query when present.
    pub uri: Bytes<'a>,
    /// Protocol bytes, if supplied by the host.
    pub protocol: Bytes<'a>,
    /// Ordered headers, including repeated fields.
    pub headers: Vec<Header<'a>>,
    /// Complete request body bytes available to the engine.
    pub body: Bytes<'a>,
}

/// Response data retained for the lifetime of a transaction.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResponseInput<'a> {
    /// Response status code, when known.
    pub status: Option<u16>,
    /// Ordered response headers, including repeated fields.
    pub headers: Vec<Header<'a>>,
    /// Complete response body bytes available to the engine.
    pub body: Bytes<'a>,
}

/// Per-transaction request and response inputs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransactionInput<'a> {
    /// Request side.
    pub request: RequestInput<'a>,
    /// Response side.
    pub response: ResponseInput<'a>,
}

impl<'a> RequestInput<'a> {
    /// Builds a request with borrowed inputs.
    pub fn borrowed(method: &'a [u8], uri: &'a [u8], body: &'a [u8]) -> Self {
        Self {
            method: Cow::Borrowed(method),
            uri: Cow::Borrowed(uri),
            body: Cow::Borrowed(body),
            ..Self::default()
        }
    }

    /// Builds a request by moving owned inputs.
    pub fn owned(method: Vec<u8>, uri: Vec<u8>, body: Vec<u8>) -> RequestInput<'static> {
        RequestInput {
            method: Cow::Owned(method),
            uri: Cow::Owned(uri),
            body: Cow::Owned(body),
            ..RequestInput::default()
        }
    }

    /// Returns the target path without the query portion.
    pub fn path(&self) -> &[u8] {
        self.uri.split(|b| *b == b'?').next().unwrap_or_default()
    }

    /// Returns the final path component, excluding the query portion.
    pub fn filename(&self) -> &[u8] {
        let path = self.path();
        let start = path.iter().rposition(|b| *b == b'/').map_or(0, |i| i + 1);
        &path[start..]
    }

    /// Returns the query bytes, excluding `?`, or `None` when there is no query.
    pub fn query(&self) -> Option<&[u8]> {
        self.uri
            .iter()
            .position(|b| *b == b'?')
            .map(|i| &self.uri[i + 1..])
    }
}
