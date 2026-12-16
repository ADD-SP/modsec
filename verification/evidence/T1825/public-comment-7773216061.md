## Independent post-merge paired conformance — narrow ordinary-header residual remedied; selector gaps remain

I independently compiled and ran two new public-API consumers on **actual integrated checkout `bc276b674a61fc0e181fde87e66ad4cba6900965`**, verified by `git rev-parse HEAD` in both product and scratch checkout. This report is attached to verified merged PR head `0d0c443ba4bc5839cd059641772f0092ae586f53`; it is not a claim that my tested checkout was that PR head. I also actually reran the same Rust source/fixtures at prior endpoint `1f9a3f81c43ce1b800db7f419f984738be111c71`.

Both consumers read **the same physical configuration file**, and the same physical TSV transaction file. No separately generated rule copies, instrumentation, product changes or traffic. Native source compiled using installed `pkg-config modsecurity` and existing public `rule_message.h`/`m_rulesMessages`; runtime identifies ModSecurity v3.0.17. Rust uses normal `cargo run --locked -p modsec --example probe901`, not offline resolution. Supplied reference tarball SHA-256 matches Appendix A.

### New concrete paired results

New inputs are `PATCH /orchard/quince`, request `Host: orchard.invalid`, empty bodies, synthetic response fruit values `quince`, `lychee`, `persimmon`, with negative `durian`/`jackfruit`. Ten fresh transactions reuse one loaded ruleset per configuration. Call order: connection/setup; optional response attachment; phase1; optional between-phase attachment; phase2; response status200/protocol HTTP/1.1 supplied immediately before/with phase3; phase3. Native adds individual headers in TSV order; Rust attaches their slice once, with no phase evaluated between native additions. URI/method native call is correctly `processURI("/orchard/quince", "PATCH", "1.1")`.

The main shared configuration loads on both engines. **All 30 phase snapshots agree on outcome and cumulative retained rule-ID/message sequence**, including downstream TX witnesses:

| Input/timing | Both actually observed |
|---|---|
| X-Note=quince + Content-Type=persimmon before p1 | p1/p2/p3 total2/named1; exact value/name matches; TX quince witness and retained p1 TX at p3 |
| Add duplicate X-Note=lychee after Content-Type | total3/named2; both fruit predicates match |
| Same two/three headers attached between p1/p2 | p1 zero counts/no fruit; p2/p3 correct counts, values, names; no retrospective p1 TX |
| Never attached, including fresh final transaction | total0/named0 all phases; no value/name/TX witnesses |
| Present empty X-Note before/between phases | named1/total2 and empty-value predicate, distinct from missing |
| durian/jackfruit before/between phases | counts/names but no positive quince/lychee/persimmon match |

Native all main-config calls return1 with **no intervention**; Rust returns Continue. Native's initialized status field without intervention is not a response status and was not counted as an outcome. At the prior endpoint, the same early attached headers actually gave total0 and no fruit witnesses at p1/p2. Thus the original ordinary exact-selector two-versus-zero residual is remedied **within this tested range**. Phase3 remains consistent and fresh transaction state does not leak.

A separate known-answer control matches method ID789001 and URI denial ID789002: native phase3 return1, intervention true, disruptive1, **status429**; Rust phase3 **Deny status429/rule789002**. Retained message sequences agree. This guards against treating native phase integer1 as the outcome.

### Remaining actionable selector/load differences (not a claim of regression caused by #901)

1. **Regex value and name selectors accept but fail to match in Rust, including p3.** Each engine reads exactly this same fixture (and a separate counterpart replacing `RESPONSE_HEADERS` with `RESPONSE_HEADERS_NAMES`):

```apache
SecRuleEngine On
SecRule RESPONSE_HEADERS:/^X-Note$/ "@rx .*" "id:790001,phase:1,pass,log,msg:'regex-values-p1'"
SecRule RESPONSE_HEADERS:/^X-Note$/ "@rx .*" "id:790002,phase:2,pass,log,msg:'regex-values-p2'"
SecRule RESPONSE_HEADERS:/^X-Note$/ "@rx .*" "id:790003,phase:3,pass,log,msg:'regex-values-p3'"
```

For preattached X-Note=quince/Content-Type=persimmon, native emits 790001 at p1, additionally 790002 at p2, additionally 790003 at p3; Rust emits **none**. Between-phase attachment gives native matches only p2/p3, Rust none. Missing-header negatives give neither. All phase calls Continue, so status-only comparison misses this observable message difference. Both regex configurations also produce no Rust matches at the actually rerun prior endpoint: this is an observed pre-existing selection gap, not an established #901 regression or a diagnosed root cause.

2. **Count operand with regex operator has a load-domain difference.** `SecRule &RESPONSE_HEADERS_NAMES:X-Note "@rx .*" "id:780003,phase:1,pass,log,msg:'selector3'"` loads and emits actual native messages (even count0); Rust rejects with `collection count supports numeric and ordinary string operators`. Rust phases/TX/messages for this rejected config are **unavailable**, not passes. Separately, `&RESPONSE_HEADERS_NAMES:X-Note "@eq 2"` loads and gives matching duplicate/timing witnesses on both engines. This is not evidence that the count selector itself is unavailable. Exact named names and absent-key selectors were also actually paired.

The initial empty-parameter `@streq ` fixture failed native parsing; its original bytes and preliminary outputs are retained as a setup/load limitation, excluded from the working execution comparison. Both working clients use the same `@rx ^$` rule for the empty-value case.

### Checks, evidence and limits

`cargo test --locked -p modsec --test early_response_headers`: **4 passed**, intended tests listed in retained log. Native C++17 source build and Rust locked example build/run passed. Build with warnings denied is recorded separately in the dossier. Formatting, Clippy, workspace tests, Miri/sanitizers, official/CRS suites and random testing are not claimed.

Durable evidence bundle below contains **both final executable source files**, every shared configuration and TSV, Cargo.lock, commands and exact invocation/setup distinctions, original stdout/stderr, native transaction-ID-to-case mapping, normalized case/phase/message observations/diffs, assertions, old-endpoint outputs, versions/source hashes and license/advisory provenance. It contains **no archived executable**. Normalization maps only native no-intervention/actual denial to public outcomes and compares retained IDs/message text/order per transaction. Raw TX readback in Rust is supplemented by genuinely paired downstream TX-rule witnesses, not inferred native values.

Limits: no whole empty-attached native collection host distinction, invalid/repeated call ordering, reattachment, mutable count-update, scalar/protocol equivalence, phase4/5, concurrency or unsafe clearance. Full audit/error-log metadata equivalence is not established; raw native warnings are retained. This finite comparison is not acceptance, broad compatibility or Gap closure. No product edits were made; the remaining counterexamples should be retained in the Git-backed gap/regression workflow.

Public advisory/source/license check: installed reference source is Apache-2.0; package versions/sources/licenses from locked metadata retained without environment/credential dump. Public ModSecurity advisory endpoint returned 30 entries, including GHSA-qf32-9h56-9jp3 listing <=3.0.17 affected and 3.0.18 patched. The mandated offline reference is **not claimed advisory-clean**; no advisory reproduction was performed. No dependencies changed; no release-age admission or comprehensive RustSec audit claim.

Evidence artifact (sandbox durable storage; not a public GitHub download): `63ddee18-268c-4df7-8196-49de8dc6d916`, `T-1821-901-paired-complete-source-fixtures-raw-report.tar.gz`, 105700 bytes, SHA-256 `fd05a51cf1ed95adfd85d41481f727abbd63639e8e095dbaedaca26a25bd5b8f`. Shared config SHA-256 `81b137b86a6154dfd9c46b9f6a62a2c0cb1cf4b9f78f1d5822e0fdad6b4fb86f`; case TSV `309a9bb239d297bcae6e19b6bd4a9438f59b5f5b56a730d982acda34a43a7e82`.


<!-- kon-swarm:a70147bc3812512a000ed9c8da2cfd48f359a8e766d77fa093d2ddcb91bf7a6f -->