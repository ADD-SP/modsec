//! Caller-owned staging for request bodies delivered in ordinary byte chunks.
use std::{error::Error, fmt};

/// Fallible failure while staging request-body bytes.
#[derive(Debug)]
pub enum RequestBodyBufferError {
    /// The accumulated length cannot be represented by `usize`.
    LengthOverflow,
    /// The allocator could not reserve the requested capacity.
    Allocation(std::collections::TryReserveError),
}
impl fmt::Display for RequestBodyBufferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthOverflow => f.write_str("request body length overflow"),
            Self::Allocation(e) => write!(f, "request body staging allocation failed: {e}"),
        }
    }
}
impl Error for RequestBodyBufferError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::LengthOverflow => None,
            Self::Allocation(e) => Some(e),
        }
    }
}

/// Caller-owned, contiguous storage for assembling request-body chunks before phase two.
///
/// Used directly, [`append`](Self::append) only stages bytes: attach
/// [`as_slice`](Self::as_slice) once with [`crate::Transaction::set_request_body`]
/// and policy runs at phase two. Alternatively, lend this buffer to
/// [`crate::Transaction::begin_request_body_append`]: that session applies ordinary
/// body limits at each append, borrows the first retained chunk, and uses this
/// storage only when coalescing multiple nonempty chunks. Neither mode runs rules
/// or processors while appending.
///
/// Keep storage alive and immutable while the transaction or any body decision
/// borrows it, including after the append session finishes or drops. Attaching an
/// empty buffer means present-empty; a session with no append leaves the body absent.
#[derive(Debug, Default)]
pub struct RequestBodyBuffer(Vec<u8>);

/// Borrowed request-body fragments collected before explicit completion.
///
/// Append retains ordinary non-`'static` slices without copying. Once input is
/// complete, [`finish_into`](Self::finish_into) coalesces exactly once into
/// caller-owned storage; attach that storage using `Transaction::set_request_body`
/// before phase two. Keep both storage and the fragments' backing data alive and
/// immutable until the transaction and borrowed results are dropped. This is
/// synchronous staging, not streaming parsing or append-time policy enforcement.
///
/// ```
/// use modsec::{Engine, Request, RequestBodyBuffer, RequestBodySegments};
/// let rules = Engine.load("SecRuleEngine On\n").unwrap();
/// let first = b"fruit=pe";
/// let last = b"ar";
/// let mut segments = RequestBodySegments::new();
/// segments.append(first).unwrap();
/// segments.append(b"").unwrap();
/// segments.append(last).unwrap();
/// let mut body = RequestBodyBuffer::new();
/// let mut tx = rules.transaction(Request::new("POST"));
/// tx.process_request_headers().unwrap();
/// tx.set_request_body_segments(&segments, &mut body).unwrap();
/// assert_eq!(tx.request_body(), Some(b"fruit=pear".as_slice()));
/// ```
#[derive(Debug, Default)]
pub struct RequestBodySegments<'a> {
    parts: Vec<&'a [u8]>,
    len: usize,
}
impl<'a> RequestBodySegments<'a> {
    /// Start collecting a present request body.
    pub fn new() -> Self {
        Self::default()
    }
    /// Retain one ordinary borrowed segment; empty segments are valid.
    pub fn append(&mut self, part: &'a [u8]) -> Result<(), RequestBodyBufferError> {
        let len = self
            .len
            .checked_add(part.len())
            .ok_or(RequestBodyBufferError::LengthOverflow)?;
        self.parts
            .try_reserve(1)
            .map_err(RequestBodyBufferError::Allocation)?;
        self.parts.push(part);
        self.len = len;
        Ok(())
    }
    /// Complete the logical body in reusable caller-owned contiguous storage.
    /// On failure `output` is unchanged. Empty parts preserve present-empty semantics.
    pub fn finish_into(
        &self,
        output: &mut RequestBodyBuffer,
    ) -> Result<(), RequestBodyBufferError> {
        output
            .0
            .try_reserve(self.len)
            .map_err(RequestBodyBufferError::Allocation)?;
        output.0.clear();
        for part in &self.parts {
            output.0.extend_from_slice(part);
        }
        Ok(())
    }
    /// Number of bytes in the logical body.
    pub fn len(&self) -> usize {
        self.len
    }
    /// Whether all retained segments are empty (completion still yields a present body).
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Return the sole input segment when completion can avoid coalescing.
    pub(crate) fn single_segment(&self) -> Option<&'a [u8]> {
        (self.parts.len() == 1).then(|| self.parts[0])
    }
}

impl RequestBodyBuffer {
    /// Create an empty staging buffer.
    pub fn new() -> Self {
        Self::default()
    }
    /// Append exactly these bytes. Empty chunks are no-ops; no UTF-8 conversion occurs.
    /// On a returned error the buffer is unchanged.
    pub fn append(&mut self, chunk: &[u8]) -> Result<(), RequestBodyBufferError> {
        let new_len = self
            .0
            .len()
            .checked_add(chunk.len())
            .ok_or(RequestBodyBufferError::LengthOverflow)?;
        self.0
            .try_reserve(new_len - self.0.len())
            .map_err(RequestBodyBufferError::Allocation)?;
        self.0.extend_from_slice(chunk);
        Ok(())
    }
    /// Replace storage with two retained slices after one reservation.
    /// The reservation covers the total post-clear length, accounting for current
    /// length because try_reserve accepts an additional length. All fallible work
    /// precedes clear/copy; safe borrows exclude slices aliasing this mutable buffer.
    pub(crate) fn replace_pair(
        &mut self,
        first: &[u8],
        last: &[u8],
    ) -> Result<(), RequestBodyBufferError> {
        let len = first
            .len()
            .checked_add(last.len())
            .ok_or(RequestBodyBufferError::LengthOverflow)?;
        self.0
            .try_reserve(len.saturating_sub(self.0.len()))
            .map_err(RequestBodyBufferError::Allocation)?;
        self.0.clear();
        self.0.extend_from_slice(first);
        self.0.extend_from_slice(last);
        Ok(())
    }
    /// Borrow the concatenated bytes without copying.
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
    /// Number of staged bytes.
    pub fn len(&self) -> usize {
        self.0.len()
    }
    /// Whether no bytes have been staged.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Clear staged bytes after all transactions borrowing this buffer have ended.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}
