//! Safe, synchronous transaction lifecycle primitives.
//!
//! This crate currently models request byte storage and phase ordering only; it
//! does not parse rules, execute them, or claim ModSecurity compatibility.

use std::error::Error;
use std::fmt;

/// A byte input either borrowed from the caller or owned by the transaction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Input<'a> {
    /// Zero-copy input. The borrow must remain valid for the transaction lifetime.
    Borrowed(&'a [u8]),
    /// Input copied into transaction-owned storage.
    Owned(Vec<u8>),
}

impl Input<'_> {
    /// Returns the original bytes without imposing UTF-8 validity.
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Borrowed(bytes) => bytes,
            Self::Owned(bytes) => bytes,
        }
    }

    /// Copies the input and returns a value independent of its source lifetime.
    pub fn into_owned(self) -> Input<'static> {
        Input::Owned(self.as_bytes().to_vec())
    }
}

/// Ordered transaction processing phases.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Phase {
    /// Request headers are available.
    RequestHeaders,
    /// Request body is available.
    RequestBody,
    /// Response headers are available.
    ResponseHeaders,
    /// Response body is available.
    ResponseBody,
    /// Transaction processing is complete.
    Complete,
    /// Logging/finalization follows normal response processing.
    Logging,
}

/// Error returned for invalid lifecycle transitions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransactionError {
    /// The requested phase is not the immediate next phase.
    InvalidPhase { current: Phase, requested: Phase },
}

impl fmt::Display for TransactionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPhase { current, requested } => {
                write!(f, "cannot enter {requested:?} after {current:?}")
            }
        }
    }
}

impl Error for TransactionError {}

/// Borrowing request data plus a synchronous, ordered phase cursor.
#[derive(Debug)]
pub struct Transaction<'input> {
    request_headers: Input<'input>,
    request_body: Input<'input>,
    response_headers: Option<Input<'input>>,
    response_body: Option<Input<'input>>,
    phase: Phase,
}

impl<'input> Transaction<'input> {
    /// Creates a transaction from borrowed request bytes without copying them.
    pub fn new(request_headers: &'input [u8], request_body: &'input [u8]) -> Self {
        Self {
            request_headers: Input::Borrowed(request_headers),
            request_body: Input::Borrowed(request_body),
            response_headers: None,
            response_body: None,
            phase: Phase::RequestHeaders,
        }
    }

    /// Creates a transaction with request data copied into owned buffers.
    pub fn from_owned(request_headers: Vec<u8>, request_body: Vec<u8>) -> Transaction<'static> {
        Transaction {
            request_headers: Input::Owned(request_headers),
            request_body: Input::Owned(request_body),
            response_headers: None,
            response_body: None,
            phase: Phase::RequestHeaders,
        }
    }

    /// Reads original request headers, including non-UTF-8 bytes.
    pub fn request_headers(&self) -> &[u8] {
        self.request_headers.as_bytes()
    }

    /// Reads original request body, including non-UTF-8 bytes.
    pub fn request_body(&self) -> &[u8] {
        self.request_body.as_bytes()
    }

    /// Sets borrowed response bytes, retaining them for later lifecycle phases.
    pub fn with_response(mut self, headers: &'input [u8], body: &'input [u8]) -> Self {
        self.response_headers = Some(Input::Borrowed(headers));
        self.response_body = Some(Input::Borrowed(body));
        self
    }

    /// Reads response headers when supplied.
    pub fn response_headers(&self) -> Option<&[u8]> {
        self.response_headers.as_ref().map(Input::as_bytes)
    }

    /// Reads response body when supplied.
    pub fn response_body(&self) -> Option<&[u8]> {
        self.response_body.as_ref().map(Input::as_bytes)
    }

    /// Returns the current lifecycle phase.
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Advances to the immediately following phase, or returns a typed error.
    pub fn advance(&mut self, requested: Phase) -> Result<(), TransactionError> {
        let next = match self.phase {
            Phase::RequestHeaders => Phase::RequestBody,
            Phase::RequestBody => Phase::ResponseHeaders,
            Phase::ResponseHeaders => Phase::ResponseBody,
            Phase::ResponseBody => Phase::Logging,
            Phase::Logging => Phase::Complete,
            Phase::Complete => {
                return Err(TransactionError::InvalidPhase {
                    current: self.phase,
                    requested,
                });
            }
        };
        if requested != next {
            return Err(TransactionError::InvalidPhase {
                current: self.phase,
                requested,
            });
        }
        self.phase = requested;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn borrows_arbitrary_bytes_across_phases() {
        let headers = [b'X', 0xff];
        let body = [0, 0xfe, b'a'];
        let mut tx = Transaction::new(&headers, &body);
        assert_eq!(tx.request_headers(), &headers);
        assert_eq!(tx.request_body(), &body);
        tx.advance(Phase::RequestBody).unwrap();
        assert_eq!(tx.request_body(), &body);
    }

    #[test]
    fn owned_conversion_detaches_from_borrow() {
        let source = vec![0xff, 0];
        let owned = Input::Borrowed(&source).into_owned();
        drop(source);
        assert_eq!(owned.as_bytes(), &[0xff, 0]);
    }

    #[test]
    fn rejects_skips_and_completes_once() {
        let mut tx = Transaction::from_owned(vec![], vec![]);
        assert_eq!(
            tx.advance(Phase::ResponseHeaders),
            Err(TransactionError::InvalidPhase {
                current: Phase::RequestHeaders,
                requested: Phase::ResponseHeaders
            })
        );
        for phase in [
            Phase::RequestBody,
            Phase::ResponseHeaders,
            Phase::ResponseBody,
            Phase::Logging,
            Phase::Complete,
        ] {
            tx.advance(phase).unwrap();
        }
        assert!(matches!(
            tx.advance(Phase::Complete),
            Err(TransactionError::InvalidPhase { .. })
        ));
    }

    #[test]
    fn response_borrows_are_retained_and_logging_is_final_phase() {
        let (headers, body) = (b"response".as_slice(), &[0xff, 0][..]);
        let tx = Transaction::new(b"request", b"body").with_response(headers, body);
        let mut tx = tx;
        for phase in [
            Phase::RequestBody,
            Phase::ResponseHeaders,
            Phase::ResponseBody,
        ] {
            tx.advance(phase).unwrap();
        }
        assert_eq!(tx.response_headers(), Some(headers));
        assert_eq!(tx.response_body(), Some(body));
        tx.advance(Phase::Logging).unwrap();
        assert_eq!(tx.phase(), Phase::Logging);
        tx.advance(Phase::Complete).unwrap();
        assert!(tx.advance(Phase::Logging).is_err());
    }

    #[test]
    fn rejects_repeated_and_out_of_order_transitions_without_mutation() {
        let mut tx = Transaction::from_owned(vec![], vec![]);
        for requested in [Phase::RequestHeaders, Phase::ResponseBody, Phase::Logging] {
            assert!(tx.advance(requested).is_err());
            assert_eq!(tx.phase(), Phase::RequestHeaders);
        }
    }

    #[test]
    fn borrowed_transaction_is_send_and_keeps_lifetime_across_thread() {
        let headers = [1, 2];
        let body = [3, 4];
        let tx = Transaction::new(&headers, &body);
        thread::scope(|scope| {
            let joined = scope.spawn(move || tx.request_body().to_vec());
            assert_eq!(joined.join().unwrap(), body);
        });
    }
}
