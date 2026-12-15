# T1191: Outer-quoted target lists

- Category: feature / compatibility
- Status: implementation regression coverage added; v3.0.17 differential evidence pending
- Scope: ordinary `SecRule` target fields enclosed in double quotes; comma and pipe list separators. Operator argument envelopes are excluded.
- Discovered on: assignment base `92762f6a7ed660c0b0b771002ec74908c118538c`; implementation head `a8035e8b74e118733f1721bd67e3a0e8cb5ec0f7` (follow-up regressions are on the current PR head).
- Input: see `crates/modsec/tests/outer_quoted_targets.rs`.
- Rust observed: both list forms are accepted; for `REQUEST_METHOD, REQUEST_URI` with `@streq POST`, and `REQUEST_METHOD|REQUEST_URI` with `@streq /fruit`, ordinary `pass,log` rules produce their respective message on matching synthetic requests; fresh nonmatching transactions retain no matching message. Text and labeled in-memory sources agree. Leading/trailing/repeated separator cases reject.
- v3.0.17 observed: not yet measured. No compatibility claim is made.
- Reproduction: `cargo test -p modsec --test outer_quoted_targets --locked`.
- Root cause/fix: generated SecRule grammar admits one outer-quoted target field; the generated target-list grammar treats comma and pipe as separators while retaining selector/regex contents atomically. See PR #652.
- Remaining: perform same-input local v3.0.17 admission/effect comparison; exercise filesystem source path; record exact outcomes here before closing.
