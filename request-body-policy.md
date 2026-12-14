# Request body policy: implementation and validation

This document is the canonical, current description of request-body policy support in PR #137 and supersedes any stale statements in the PR description.

The transaction retains borrowed request bytes and exposes the computed body decision, including original and inspected byte counts, access state, limit overflow, inbound-data-error, and rejection. `ProcessPartial` passes only the permitted borrowed prefix to phase-two evaluation; the original body remains available from the transaction accessor. With request-body access disabled, no bytes are inspected, but Engine On still enforces an over-limit Reject: native v3.0.17 public-API evidence confirms Access Off + Engine On + Reject produces a 403 intervention. A zero limit means unlimited; a body exactly at the configured limit is not over limit. DetectionOnly records an inbound-data error for a Reject policy but does not reject the host request. In engine On, Reject is host-visible as `Outcome::RequestBodyRejected { status: 403 }`.

Integration coverage loads actual configuration and processes transactions for access Off (including over-limit rejection while inspected bytes stay empty), DetectionOnly plus Reject, zero and exact/over-limit boundaries, partial and reject outcomes, and invalid access/limit/action settings. The following checks passed on the earlier head `80b034866a2a706a9e6e8a3d4ea5ea8b2164b5ae`; rerun results for this fix are recorded in the PR update:

```text
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

A benign synthetic plain-text probe against unmodified ModSecurity v3.0.17's public API observed append/process success for body sizes 2 and 3 at limit 3; size 4 under Reject produced intervention status 403. The unchanged recommended config `/opt/modsecurity-3.0.17/modsecurity.conf-recommended` (11,379 bytes) was attempted without trimming or modification but fails loading at line 46 on an unsupported directive. Consequently, a before/after load measurement could not be made; no live requests were sent.

A phase-two rule can now target scalar `REQUEST_BODY`: with limit 6 and `ProcessPartial`, a rule matching `needle` denies when it occurs in the inspected prefix, but does not match when those bytes occur only after the first six bytes. This makes prefix visibility observable without adding URLENCODED parsing. URLENCODED argument parsing, multipart/file limits, and processors remain out of scope. `ctl:forceRequestBodyVariable=on|off` is accepted in `SecAction` and `SecRule`; native v3.0.17 public-API controls with fruit text found no observable effect: phase-two `REQUEST_BODY` matching and intervention are identical with on, off, and omitted. The implementation accordingly treats this ctl as a validated no-op. Reproduction and raw output: `verification/force-request-body-variable/`. No new dependencies or unsafe code were added.

## `SecRequestBodyNoFilesLimit` (current slice)

The directive is parsed as a nonnegative byte count (zero disables this additional cap). In this slice the transaction applies it only to `application/x-www-form-urlencoded`; the ordinary/default path does not apply it, matching native v3.0.17. The effective inspection/reject boundary for URLENCODED is the smaller nonzero value of this directive and `SecRequestBodyLimit`. Strictly greater-than is oversized; equality is accepted. Request-body action and engine-mode effects are shared with `SecRequestBodyLimit`. Other explicit content types are not treated as supported non-file processors by this slice: JSON, XML, multipart/file handling are intentionally not implemented here.

Native v3.0.17 source (`src/transaction.cc`, request-body phase) applies the non-file limit to URLENCODED, JSON, and XML using total buffered body bytes; multipart uses separately computed non-file bytes. It does not apply this directive on the ordinary/default body path. The Rust ordinary-body behavior is aligned; multipart's native calculation is not modeled. Native checks are strict `>` and set `REQBODY_ERROR`/`INBOUND_DATA_ERROR`, then skip processor parsing for URLENCODED/JSON/XML when exceeded. This engine slice exposes body decision/error and host rejection through its existing API rather than implementing native variables/log messages. No live traffic was sent.

The intact upstream recommended file SHA-256 `3c48278f2746593bb98ba342cc0c9eeb0ee447829c1f74bad8756770afd8533a` was passed directly to `Engine::load_file`. Before this slice it first rejected line 46 (`SecRequestBodyNoFilesLimit`); after directive handling it advances to line 58 (`invalid or unsupported directive syntax`). The native `modsec-rules-check` accepted that same file and reported seven loaded rules. This records progress, not full recommended-config compatibility.

Native `modsec-rules-check` config-stage probe: with engine On and request-body limit 1,048,576, `SecRequestBodyNoFilesLimit` values `0`, `1`, `131072`, and `999999999` each loaded (zero rules); `Off`, `-1`, and `nope` each failed config loading. This was configuration-only, not a native transaction/body-stage comparison. Rust load tests reject negative and nonnumeric values; Rust accepts numeric `Off` is deliberately not supported.
