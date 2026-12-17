# Scalar request counts

`SecRule` count selectors treat a supported scalar request variable as one value, not as the number of bytes in its value. The measured supported selectors are `&REQUEST_METHOD`, `&REQUEST_URI`, `&REQUEST_URI_RAW`, and `&QUERY_STRING`. For example, `&REQUEST_METHOD "@eq 1"` matches for `HEAD` as well as other supplied method values. A query string with no query delimiter and an explicitly empty query are both scalar values. Keyed forms are rejected. This support does not claim parity for absent `REQUEST_PROTOCOL`.

See [the scoped compatibility evidence and limitations](../verification/gaps/REQUEST-SCALAR-COUNT-001.md).
