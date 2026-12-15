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
/// This helper does not run engine policy or phases while appending. The host attaches
/// [`as_slice`](Self::as_slice) once using `Transaction::set_request_body`; body limits
/// and inspection policy therefore run at the usual phase-two point. Keep this buffer
/// alive and immutable while the transaction or any request-body decision borrows it.
/// An empty buffer is still a present body when attached; not attaching it means absent.
#[derive(Debug, Default)]
pub struct RequestBodyBuffer(Vec<u8>);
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
