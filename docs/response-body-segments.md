# Segmented response body

`Transaction::submit_response_body_segments` completes borrowed fragments into caller-owned `RequestBodyBuffer`, then submits one ordinary complete response body. It is synchronous staging, not streaming parsing: phase four sees the concatenated bytes once, so labels spanning fragment boundaries match normally. Content-Type and the attached status are unchanged. The buffer must remain alive and immutable until the transaction is dropped; the resulting `Transaction::response_body()` and retained-body view borrow it. No body (`None`) differs from a submitted empty body (`Some(&[])`).

The fragment list keeps non-`'static` host slices borrowed. Completion coalesces into caller-owned storage before submission (including one fragment); the transaction therefore retains the same lifetime and contiguous API contract as existing submissions. A failed ordering/duplicate submission is typed as `ResponseSegmentError::Attachment(ResponseAttachmentError::...)`; allocation/length failures are `ResponseSegmentError::Buffer`. A failed operation does not attach a body; a caller may retry with fresh storage. Do not mutate/clear storage while the transaction is alive.

Run the isolated regression with `RUSTFLAGS='-D warnings' cargo test --locked -p modsec --test response_body_submission`.
