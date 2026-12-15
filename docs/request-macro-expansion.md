# Request macro expansion in setvar values

## Status and scope

This is the canonical design and scope description for request-context macros
in `setvar` values. It supersedes the inaccurate Design, Scope and omissions,
and Tests summary in the original description of [PR #131](https://github.com/ADD-SP/modsec/pull/131); the available PR publication operation did not edit that body.

The change uses the existing byte-state expansion path for `setvar` values
processed by `SecRule` and `SecAction`, borrowing active request/connection
context. It adds no copied request store or parallel parser. Existing TX,
`REQUEST_METHOD`, and matched-context expansion is retained. Supported
spellings are `%{REQUEST_HEADERS.<name>}`, `%{REQUEST_HEADERS:<name>}`, and
`%{REMOTE_ADDR}`.

## Behavior

- Header names compare ASCII case-insensitively.
- Repeated matching headers: macro lookup scans in reverse and selects the
  last matching borrowed header. This is macro-specific; general
  `RequestVariables` multi-value ordering/representation is unchanged.
- `REMOTE_ADDR` resolves from active connection context.
- `REMOTE_HOST` resolves to the same host-supplied remote address bytes as
  `REMOTE_ADDR`; it does not perform DNS lookup. If the host omits that input,
  both selectors are missing. This value is borrowed from the request.
- An absent request header reference expands to zero bytes, including between
  adjacent literal bytes. A present empty header also contributes zero bytes.
  This is specific to a syntactically valid request-header reference; unknown
  references and malformed references remain errors.
- A present empty header is an input to expansion. In the marked-value fixture
  recorded for #131 comment 7710402771, native v3.0.17 selected `leftright`
  for both a missing header and a present-empty header. The corrected Engine
  regression asserts that same observable result; this claim is limited to
  that fixture and does not imply a blanket missing-variable fallback.

Borrowing the existing context avoids duplicate request state. The
macro-specific duplicate behavior reflects the tested pinned v3.0.17
public-API outcomes, without changing collection lookup.

## Evidence, limitations, and regressions

`verification/gaps/SETVAR-HEADER-DUPLICATE-001.md` records the v3.0.17
environment, synthetic public-API inputs, raw outcomes, limitations, code
change, and regression names. Five probes cover missing, present-empty,
alternate-case name, and duplicate values in both orders. They show later-value
selection for tested duplicate cases. The initial standalone missing/empty
selectors did not intervene, but did not test their expanded bytes. The marked-
value #131 follow-up separately tested missing and present-empty in the same
fixture and both selected `leftright`. Neither set of probes establishes
exhaustive native behavior. The native harness was temporary and is not
committed; no claim beyond these limited observations is intended.

Public Engine regressions exercise SecAction/SecRule expansion, successive
transactions, documentation-range IPv4/IPv6 addresses, case-insensitive names,
empty/missing headers, duplicate ordering, and malformed macros. Macro
duplicate behavior and unchanged collection behavior have separate assertions.
The gap record names the tests and reports workspace, Clippy, and fmt checks.

Out of scope: initcol binding, TX regex action repetition, live traffic, and
exhaustive pinned-engine parity. No behavior outside the recorded synthetic
tests and native probes is claimed.

Reproduction from repository root:

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

The suite includes the §2.1 three-transaction example. The gap record gives
native probe rules/outcomes. The original PR description is superseded because
it incorrectly states first-value duplicate selection; implementation and
regressions use last-value selection.
