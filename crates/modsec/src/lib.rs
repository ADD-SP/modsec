//! A native Rust rule engine compatible with ModSecurity.
//!
//! The transaction API is synchronous and retains request data using ordinary
//! Rust lifetimes. This initial API models input ownership and phase ordering;
//! it does not execute rules.
//!
//! # Borrowed transaction data
//!
//! ```
//! use modsec::{Body, Headers, Metadata, RuleSet, Transaction};
//! use std::sync::Arc;
//!
//! let uri = b"/items".to_vec();
//! let name = b"content-type".to_vec();
//! let value = b"application/octet-stream".to_vec();
//! let body = b"payload".to_vec();
//! let mut tx = Transaction::new(Arc::new(RuleSet::new()), Metadata::default());
//! tx.connection(&uri)?;
//! tx.request_headers(Headers::borrowed([(&name[..], &value[..])]))?;
//! tx.request_body(Body::borrowed(&body))?;
//! assert_eq!(tx.request_body_bytes(), Some(&body[..]));
//! # Ok::<(), modsec::TransactionError>(())
//! ```
//!
//! A transaction may move to a scoped thread while its borrowed inputs remain
//! alive. The input lifetime prevents returning it after those inputs expire.
//! ```
//! use modsec::{Metadata, RuleSet, Transaction};
//! use std::sync::Arc;
//!
//! let uri = b"/";
//! let mut tx = Transaction::new(Arc::new(RuleSet::new()), Metadata::default());
//! tx.connection(uri)?;
//! std::thread::scope(|scope| scope.spawn(move || assert_eq!(tx.uri(), Some(&b"/"[..]))).join().unwrap());
//! # Ok::<(), modsec::TransactionError>(())
//! ```
//!
//! Borrowed transaction data cannot outlive its source:
//! ```compile_fail
//! use modsec::{Metadata, RuleSet, Transaction};
//! use std::sync::Arc;
//! let mut tx;
//! {
//!     let uri = Vec::from(&b"/"[..]);
//!     tx = Transaction::new(Arc::new(RuleSet::new()), Metadata::default());
//!     tx.connection(&uri).unwrap();
//! }
//! let _ = tx.uri();
//! ```

#![forbid(unsafe_code)]

use std::borrow::Cow;
use std::error::Error;
use std::fmt;
use std::sync::Arc;

/// Opaque immutable compiled-rule snapshot.
///
/// This scaffold does not yet contain compiled rules or execute them.
#[derive(Debug, Default)]
pub struct RuleSet;

impl RuleSet {
    /// Creates an empty snapshot for transaction ownership and API integration.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

/// Byte-oriented metadata associated with one transaction.
#[derive(Clone, Debug, Default)]
pub struct Metadata<'input> {
    /// Optional host-provided transaction identifier.
    pub transaction_id: Option<Cow<'input, [u8]>>,
}

/// A header name/value pair represented as bytes.
pub type Header<'input> = (Cow<'input, [u8]>, Cow<'input, [u8]>);

/// Request or response headers, preserving borrowed or owned storage.
#[derive(Clone, Debug, Default)]
pub struct Headers<'input>(Vec<Header<'input>>);

impl<'input> Headers<'input> {
    /// Creates headers from owned-or-borrowed byte pairs.
    #[must_use]
    pub fn new(headers: impl IntoIterator<Item = Header<'input>>) -> Self {
        Self(headers.into_iter().collect())
    }

    /// Creates headers borrowing their names and values.
    #[must_use]
    pub fn borrowed(headers: impl IntoIterator<Item = (&'input [u8], &'input [u8])>) -> Self {
        Self::new(
            headers
                .into_iter()
                .map(|(name, value)| (Cow::Borrowed(name), Cow::Borrowed(value))),
        )
    }

    /// Returns retained headers as byte slices.
    pub fn as_bytes(&self) -> impl Iterator<Item = (&[u8], &[u8])> {
        self.0
            .iter()
            .map(|(name, value)| (name.as_ref(), value.as_ref()))
    }
}

/// A request or response body represented without UTF-8 assumptions.
#[derive(Clone, Debug)]
pub struct Body<'input>(Cow<'input, [u8]>);

impl<'input> Body<'input> {
    /// Creates a body from owned-or-borrowed bytes.
    #[must_use]
    pub fn new(bytes: impl Into<Cow<'input, [u8]>>) -> Self {
        Self(bytes.into())
    }

    /// Creates a body borrowing caller-owned bytes.
    #[must_use]
    pub const fn borrowed(bytes: &'input [u8]) -> Self {
        Self(Cow::Borrowed(bytes))
    }

    /// Returns the retained body bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// The current transaction phase.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    /// Awaiting connection/URI data.
    Connection,
    /// Awaiting request headers.
    RequestHeaders,
    /// Awaiting request body.
    RequestBody,
    /// Awaiting response headers.
    ResponseHeaders,
    /// Awaiting response body.
    ResponseBody,
    /// Response body was supplied; ready to finalize.
    ResponseBodySubmitted,
    /// Transaction has been finalized.
    Finished,
}

/// Outcome of a synchronous transaction phase.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageOutcome {
    /// Phase accepted; the next phase may be submitted.
    Continue,
    /// Transaction finalized.
    Complete,
}

/// Typed transaction lifecycle or input error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransactionError {
    /// The requested input does not match the current phase.
    InvalidTransition { expected: Phase, actual: Phase },
}

impl fmt::Display for TransactionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTransition { expected, actual } => {
                write!(
                    f,
                    "invalid transaction phase: expected {expected:?}, currently {actual:?}"
                )
            }
        }
    }
}

impl Error for TransactionError {}

/// A transaction with independent state and retained input borrows.
///
/// The rule snapshot is shared immutably. Borrowed inputs must outlive this
/// transaction; use owned [`Cow`] values when host buffers must be reused.
#[derive(Debug)]
pub struct Transaction<'input> {
    _rules: Arc<RuleSet>,
    metadata: Metadata<'input>,
    phase: Phase,
    uri: Option<Cow<'input, [u8]>>,
    request_headers: Option<Headers<'input>>,
    request_body: Option<Body<'input>>,
    response_headers: Option<Headers<'input>>,
    response_body: Option<Body<'input>>,
}

impl<'input> Transaction<'input> {
    /// Creates an independent transaction bound to an immutable rules snapshot.
    #[must_use]
    pub fn new(rules: Arc<RuleSet>, metadata: Metadata<'input>) -> Self {
        Self {
            _rules: rules,
            metadata,
            phase: Phase::Connection,
            uri: None,
            request_headers: None,
            request_body: None,
            response_headers: None,
            response_body: None,
        }
    }

    /// Returns the current phase.
    #[must_use]
    pub const fn phase(&self) -> Phase {
        self.phase
    }

    /// Returns the transaction metadata.
    #[must_use]
    pub const fn metadata(&self) -> &Metadata<'input> {
        &self.metadata
    }

    /// Supplies connection URI bytes before request headers.
    pub fn connection(
        &mut self,
        uri: impl Into<Cow<'input, [u8]>>,
    ) -> Result<StageOutcome, TransactionError> {
        self.require(Phase::Connection)?;
        self.uri = Some(uri.into());
        self.phase = Phase::RequestHeaders;
        Ok(StageOutcome::Continue)
    }

    /// Supplies request headers.
    pub fn request_headers(
        &mut self,
        headers: Headers<'input>,
    ) -> Result<StageOutcome, TransactionError> {
        self.require(Phase::RequestHeaders)?;
        self.request_headers = Some(headers);
        self.phase = Phase::RequestBody;
        Ok(StageOutcome::Continue)
    }

    /// Supplies request body bytes.
    pub fn request_body(&mut self, body: Body<'input>) -> Result<StageOutcome, TransactionError> {
        self.require(Phase::RequestBody)?;
        self.request_body = Some(body);
        self.phase = Phase::ResponseHeaders;
        Ok(StageOutcome::Continue)
    }

    /// Supplies response headers.
    pub fn response_headers(
        &mut self,
        headers: Headers<'input>,
    ) -> Result<StageOutcome, TransactionError> {
        self.require(Phase::ResponseHeaders)?;
        self.response_headers = Some(headers);
        self.phase = Phase::ResponseBody;
        Ok(StageOutcome::Continue)
    }

    /// Supplies response body bytes once. Omitting this phase via [`Self::finish`]
    /// represents an absent response body; an empty body is a submitted zero-byte body.
    pub fn response_body(&mut self, body: Body<'input>) -> Result<StageOutcome, TransactionError> {
        self.require(Phase::ResponseBody)?;
        self.response_body = Some(body);
        self.phase = Phase::ResponseBodySubmitted;
        Ok(StageOutcome::Continue)
    }

    /// Finalizes after response headers, with an optional response body.
    /// A response body may be omitted or submitted exactly once.
    pub fn finish(&mut self) -> Result<StageOutcome, TransactionError> {
        if !matches!(
            self.phase,
            Phase::ResponseBody | Phase::ResponseBodySubmitted
        ) {
            return Err(TransactionError::InvalidTransition {
                expected: Phase::ResponseBody,
                actual: self.phase,
            });
        }
        self.phase = Phase::Finished;
        Ok(StageOutcome::Complete)
    }

    /// Returns retained URI bytes, if connection input has been supplied.
    #[must_use]
    pub fn uri(&self) -> Option<&[u8]> {
        self.uri.as_deref()
    }

    /// Returns retained request-body bytes, if supplied.
    #[must_use]
    pub fn request_body_bytes(&self) -> Option<&[u8]> {
        self.request_body.as_ref().map(Body::as_bytes)
    }

    fn require(&self, expected: Phase) -> Result<(), TransactionError> {
        if self.phase == expected {
            Ok(())
        } else {
            Err(TransactionError::InvalidTransition {
                expected,
                actual: self.phase,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}

    #[test]
    fn shared_snapshot_and_transaction_thread_contracts_are_satisfied() {
        assert_send::<RuleSet>();
        assert_sync::<RuleSet>();
        assert_send::<Transaction<'_>>();
    }

    #[test]
    fn scoped_thread_can_move_transaction_with_non_static_input() {
        let uri = Vec::from(&b"/scoped"[..]);
        let mut transaction = Transaction::new(Arc::new(RuleSet::new()), Metadata::default());
        transaction.connection(&uri).unwrap();
        std::thread::scope(|scope| {
            scope
                .spawn(move || assert_eq!(transaction.uri(), Some(&b"/scoped"[..])))
                .join()
                .unwrap();
        });
    }

    #[test]
    fn owned_body_allows_caller_to_reuse_source_buffer() {
        let mut source = Vec::from(&b"first"[..]);
        let owned = Body::new(Cow::Owned(source.clone()));
        source.clear();
        let mut transaction = Transaction::new(Arc::new(RuleSet::new()), Metadata::default());
        transaction.connection(b"/").unwrap();
        transaction.request_headers(Headers::default()).unwrap();
        transaction.request_body(owned).unwrap();
        assert_eq!(transaction.request_body_bytes(), Some(&b"first"[..]));
        assert!(source.is_empty());
    }

    #[test]
    fn invalid_transition_returns_structured_error_without_mutation() {
        let mut transaction = Transaction::new(Arc::new(RuleSet::new()), Metadata::default());
        assert_eq!(
            transaction.request_body(Body::borrowed(b"body")),
            Err(TransactionError::InvalidTransition {
                expected: Phase::RequestBody,
                actual: Phase::Connection,
            })
        );
        assert_eq!(transaction.phase(), Phase::Connection);
    }

    #[test]
    fn response_body_is_optional_but_can_be_submitted_only_once() {
        let mut absent = Transaction::new(Arc::new(RuleSet::new()), Metadata::default());
        absent.connection(b"/").unwrap();
        absent.request_headers(Headers::default()).unwrap();
        absent.request_body(Body::borrowed(b"")).unwrap();
        absent.response_headers(Headers::default()).unwrap();
        assert_eq!(absent.finish(), Ok(StageOutcome::Complete));
        assert_eq!(
            absent.response_body(Body::borrowed(b"late")),
            Err(TransactionError::InvalidTransition {
                expected: Phase::ResponseBody,
                actual: Phase::Finished,
            })
        );

        let mut submitted = Transaction::new(Arc::new(RuleSet::new()), Metadata::default());
        submitted.connection(b"/").unwrap();
        submitted.request_headers(Headers::default()).unwrap();
        submitted.request_body(Body::borrowed(b"")).unwrap();
        submitted.response_headers(Headers::default()).unwrap();
        submitted.response_body(Body::borrowed(b"first")).unwrap();
        assert_eq!(
            submitted.response_body(Body::borrowed(b"second")),
            Err(TransactionError::InvalidTransition {
                expected: Phase::ResponseBody,
                actual: Phase::ResponseBodySubmitted,
            })
        );
        assert_eq!(submitted.finish(), Ok(StageOutcome::Complete));
    }

    #[test]
    fn borrowed_binary_inputs_and_rule_snapshot_are_retained_across_phases() {
        let rules = Arc::new(RuleSet::new());
        let uri = [b'/', 0xff];
        let header_name = [b'x', 0xfe];
        let header_value = [0x80, 0x00];
        let body = [0xff, 0x00, 0x81];
        let response_name = b"server";
        let response_value = b"test";
        let mut transaction = Transaction::new(Arc::clone(&rules), Metadata::default());
        assert_eq!(Arc::strong_count(&rules), 2);
        transaction.connection(&uri[..]).unwrap();
        transaction
            .request_headers(Headers::borrowed([(&header_name[..], &header_value[..])]))
            .unwrap();
        transaction.request_body(Body::borrowed(&body)).unwrap();
        assert_eq!(transaction.uri(), Some(&uri[..]));
        assert_eq!(transaction.request_body_bytes(), Some(&body[..]));
        transaction
            .response_headers(Headers::borrowed([(
                &response_name[..],
                &response_value[..],
            )]))
            .unwrap();
        transaction.response_body(Body::borrowed(b"done")).unwrap();
        assert_eq!(transaction.finish(), Ok(StageOutcome::Complete));
        assert_eq!(transaction.phase(), Phase::Finished);
        assert_eq!(Arc::strong_count(&rules), 2);
        assert_eq!(
            transaction
                .request_headers
                .as_ref()
                .unwrap()
                .as_bytes()
                .next(),
            Some((&header_name[..], &header_value[..]))
        );
    }
}
