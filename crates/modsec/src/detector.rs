//! Small byte-oriented FFI boundary for the independently vendored upstream backend.

use std::ffi::{c_char, c_int};

const RESULT_FALSE: c_int = 0;
const RESULT_TRUE: c_int = 1;

unsafe extern "C" {
    /// Calls libinjection's length-delimited SQLi detector.
    ///
    /// # Safety
    /// `input` must point to `input_len` readable bytes and `fingerprint` to
    /// at least nine writable bytes. Neither pointer is retained.
    fn libinjection_sqli(input: *const c_char, input_len: usize, fingerprint: *mut c_char)
    -> c_int;

    /// Calls libinjection's length-delimited XSS detector.
    ///
    /// # Safety
    /// `input` must point to `input_len` readable bytes. The pointer is not retained.
    fn libinjection_xss(input: *const c_char, input_len: usize) -> c_int;
}

/// Evaluate a byte slice using the standalone SQLi detector.
pub(crate) fn detect_sqli(input: &[u8]) -> Result<bool, crate::TransactionError> {
    let empty = [0u8];
    let bytes = if input.is_empty() { &empty[..] } else { input };
    let mut fingerprint = [0 as c_char; 9];
    // SAFETY: `bytes` is a live initialized slice of the exact advertised
    // length; for empty input it points at the initialized local `empty` byte.
    // `fingerprint` is a live nine-byte writable array, as required by the
    // upstream API. The call is synchronous and upstream does not retain either
    // pointer. The backend has no shared mutable state in this call interface.
    let result =
        unsafe { libinjection_sqli(bytes.as_ptr().cast(), input.len(), fingerprint.as_mut_ptr()) };
    match result {
        RESULT_FALSE => Ok(false),
        RESULT_TRUE => Ok(true),
        _ => Err(crate::TransactionError::DetectorBackend("@detectSQLi")),
    }
}

/// Evaluate a byte slice using the standalone XSS detector.
pub(crate) fn detect_xss(input: &[u8]) -> Result<bool, crate::TransactionError> {
    let empty = [0u8];
    let bytes = if input.is_empty() { &empty[..] } else { input };
    // SAFETY: `bytes` points to initialized readable storage for the advertised
    // length (including a live byte for the zero-length case). The API is
    // synchronous, length-delimited and does not retain the subject pointer.
    let result = unsafe { libinjection_xss(bytes.as_ptr().cast(), input.len()) };
    match result {
        RESULT_FALSE => Ok(false),
        RESULT_TRUE => Ok(true),
        _ => Err(crate::TransactionError::DetectorBackend("@detectXSS")),
    }
}
