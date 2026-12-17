# T2583-NAME-EFFECTS-001

Category: semantic difference. Status: confirmed, fix and independent verification pending.
Discovery: integrated `6f1947a3ec676ded002a7b545d4b1eef00edd3e7`,
public #1234 comment #7822179297 (T-2578). Current baseline:
`e5e2147632c78517bb7d7f36f9da2c1a0a6cc5d9`; intervening #1096 does not
resolve the published reduction. Task: T-2583.

## Original acceptance and remaining scope

Parent `../T2562-NAME-PATTERN-001/` preserves original selection acceptance,
before/native/Rust streams, count/context/capture reconciliation and limits.
Public #7822179297 independently accepted selection/count/context/capture and
ordered messages on integrated main: 462 complete streams agreed, 42 differed
only in later TX increment readback (504 transactions / 18 configurations,
plus 108 reductions/controls). This is provenance, not a newly executed or
whole-engine acceptance result. This record supplements, not closes, the parent.

Fresh execution at the current baseline confirms `reduction.conf`: GET
`/orchard?orch_plum=11&orch_plum=22`, native later logdata 2, Rust TX.seen 1.
Unmodified installed native runtime identifies 3.0.17; source/version validation
receipt is public #7822179297. No old artifact or historical archive is read.
`reduction-native.txt` is fresh public native output;
`reduction-baseline-rust.txt` retains the original Rust observation.

The fresh `cases.tsv` / `rules.conf` matrix adds 54 ordinary configurations,
each with a reused-ruleset empty transaction: combined/POST/GET patterns,
literal/bare controls, query, enabled URL-encoded and text-only multipart,
duplicate/distinct/interleaved/reversed names, single/absent and shared-source.
Native and Rust loads accept; phase calls succeed. `baseline-rust.txt` retains
ordered observations before fixing. Native groups first-seen equal names for
TX assignment effects, but Rust emits only one effect for combined/POST
patterns. Capture and singular message context are independently retained;
no internal traversal-order equivalence is required.

Reproduce native: `python3 verification/gaps/T2583-NAME-EFFECTS-001/reproduce.py`.
Reproduce Rust: `cargo test --locked -p modsec --test request_count arguments::name_pattern_effects:: -- --nocapture`.
The permanent regression compares ordered event streams without sorting, and
checks observer versus retained messages, TX host readback, later phase state,
and transaction isolation. Normalization retains case ID, rule ID and complete
synthetic message; native version/load/stage lines are separately retained.

An initial helper used multipart content type on the empty fresh transaction;
Rust rejected that malformed empty multipart body. The helper was corrected to
use empty URL-encoded content type on both sides before baseline measurement.
This fixture correction is not an engine compatibility conclusion.

Limits: offline ordinary synthetic functional QA only, safe public interfaces,
no detector/security tests, instrumentation, file parts, official suites,
chains, multiMatch, target updates, general pattern equivalence, malformed
selector acceptance, audit sinks or exhaustive inputs. No dependency change.
No direct unsafe edits. Retained TX values can reach existing opaque consumers;
Driver notified for independent current-head §6.4 assessment. Routine evidence
cannot substitute for it. Separate build/test/fmt/Clippy receipts follow on PR.

## Scoped correction

The standalone action scheduler omitted combined/form slash name selectors from
ordinary TX replay, although selection already retained every successful
physical candidate. Enable the existing adjacent ordinary TX assignment
schedule for one such selector, grouping candidates with the existing
first-seen helper. Do not alter selection, capture snapshots, message slots,
GET patterns, literal reverse order, chains, multiMatch, or other actions.
The original two-effect reduction and all 54 ordered matrix streams now agree
(108 transactions); `after-rust.txt` retains fresh synthetic Rust output.
Status: scoped correction implemented; independent verification pending; general
compatibility and the parent's malformed-selector acceptance gap remain open.

## Capture RHS extension

A fresh same-root variant copies `%{TX.1}` into a second accumulating TX label
alongside the matched-name copies. Native uses each selected name's capture,
not the final singular capture for every write. The first correction replayed
three increments correctly but copied the final capture three times.
`capture-before-rust.txt` retains this failure at production checkpoint
`4aaa1a32da6080964c70c60e10fb7dc7ef9f8bb0` with the new capture fixture.
`capture-rules.conf` and `capture-native.txt` retain fresh unmodified reference
results for the same 54 configurations. Reproduce only the added native scope
with `reproduce.py --kind capture`.

Reuse existing paired physical capture snapshots, publishing the corresponding
capture immediately before each ordinary TX assignment. The grouped final
candidate retains the previously measured singular capture. All three grouped
tests now pass (original reduction, 54 ordinary and 54 capture configurations,
216 matrix transactions total). Existing GET/literal/bare capture-RHS controls
are included. No header implementation or capture-source construction changed.

## Main composition

PR #1243 imports main 909f30d3b541e0ade1c6ac41c38f527e7cbb3146, retaining
both header and argument-name scheduler gates and paired capture snapshots.
The exact #1239 repeated-form regression is now enabled with unchanged
assertions. Previous dd1edb779 results remain limited to that head. New named
composition, neighboring ordinary controls, affected name-pattern tests and
§2.1 checks are recorded separately on the published integrated head.
Independent current-head review and §6.4 evidence remain required.
