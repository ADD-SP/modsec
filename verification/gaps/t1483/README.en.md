# T-1483 — declaration diagnostic physical byte ranges

Scope: local, ordinary fruit-label declaration syntax diagnostics only. Public reference: PR #776, review comment 6363706944. That report identified memory-load offsets interpreted against the document rather than the statement, and UTF-8 parser columns reported as byte offsets. This is diagnostic integrity, not native error-message parity.

Regression evidence: `crates/modsec/tests/load_error_ranges.rs` retains the original ASCII and continuation cases and adds prefixed memory source, LF/CRLF, UTF-8 signature EOF and UTF-8 malformed update declarations, plus included child-file mapping. Expected ranges are physical source byte positions (zero-width for parser points); line numbers are physical. Reproduce with `cargo test -p modsec --test load_error_ranges`.

No include admission/path policy, origin attribution, typed cause, transaction behavior, or runtime security behavior is changed. No live traffic or untrusted-path testing is involved.
