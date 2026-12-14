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

A phase-two rule can now target scalar `REQUEST_BODY`: with limit 6 and `ProcessPartial`, a rule matching `needle` denies when it occurs in the inspected prefix, but does not match when those bytes occur only after the first six bytes. This makes prefix visibility observable without adding URLENCODED parsing. URLENCODED argument parsing, multipart/file limits, processors, transaction control, and force-body are explicitly out of scope. No new dependencies or unsafe code were added.
