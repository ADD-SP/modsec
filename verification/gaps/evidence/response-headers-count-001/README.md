# T-1686 author-side paired evidence (not independent verification)

## Revisions and reproduction
- Task base: 8542d81c6971b4cd43e867de4ac31a9d497157fb.
- Exact measured post: 52045e470ed41e41be96a7417866b1ab90a43fad.
- Both actual detached worktree HEADs and successful ancestor check are in commands.log.
- run.sh builds public C++17 API against installed unchanged pkg-config modsecurity 3.0.17,
  then runs temporary Rust public examples with cargo run --locked (not --offline),
  separate /tmp/t1686/target-pre and target-post. Temporary examples are the only
  untracked worktree files. No product or GitHub edits.
- Extract to /tmp/t1686/bundle in a fresh supplied image scratch checkout with both
  commits available; bash reproduce.sh. Dependencies may resolve from installed cache;
  Cargo was not given offline mode. No test traffic or network client was used.
- Commands, compiler/runtime versions, selected environment and native archive digest
  are in commands.log; optional native build components in native-components.txt.
  Sources, shared physical rule/header/case files, both lockfiles, delta patch and
  full raw output are included. No binaries, targets, compiler trees or .git.

## Scope and actual observations
All inputs are synthetic fruit names and pass/log numeric-count rules. No identities,
adversarial samples, policies, interventions, security tests, instrumentation or live
traffic. GET /fruit, successful 200 / HTTP/1.1 response metadata; empty body. RuleSet
is reused in this exact sequence: absent, attached-empty, single, three duplicate
entries including empty, keyed three entries with another name interleaved, fresh.
Native calls processURI(uri, method, version) correctly and reads retained messages
using public modsecurity/rule_message.h; public anchored collection resolve supplies
host values without modifying native source.

Final rules.conf has SecResponseBodyAccess On without MIME directives so phases 3,
4 and 5 genuinely emit 72 ordered fruit labels total (four selectors per phase per
case). Native accepts 60 rules; both Rust revisions run to completion. Native phase
returns are 1; Rust phase outcomes are Ok(Continue). Rule counts are:
- absent/empty/fresh: total=0, X-Fruit=0, missing=0, names=0;
- single: total=1, X-Fruit=1, missing=0, names=1;
- multi: total=3, X-Fruit=3, missing=0, names=3;
- keyed: total=3, X-Fruit=2, missing=0, names=3.
All ordered rule labels match pre/native/post, including genuinely later phases.

Post-only typed host method before attachment is None; attached empty is Some(0),
single Some(1), multi/keyed Some(3); absent and fresh stay None even after all phases.
Direct Request::with_response_headers constructions are also read without phase calls;
they explicitly attach empty slices even for the absent/fresh labels, hence Some(0)
there. Public header slice pointer equality is true for every nonempty attachment.
Readback preserves empty values, duplicate names and octets. Five unsupported host
selectors retain typed UnsupportedSelector with exact original bytes at every stage.
Base has no response_headers_count method: pre.rs marks it UNAVAILABLE_AT_BASE rather
than inventing a previous host count API. Native collections have no Rust optional
attachment distinction: empty collection resolves as zero values.

## Discrepancies requiring author-owned permanent §5.5
1. RESPONSE_HEADERS_COUNT is NOT a native variable. scalar.conf is rejected by native
   with _COUNT lexer error, but accepted by BOTH Rust revisions (see SCALAR_LOAD).
   This is an existing load-acceptance discrepancy, not caused by the new host method.
   No native scalar value exists to compare. Both native and Rust reject
   &RESPONSE_HEADERS_COUNT; initial-rejected/ preserves the actual first rejected
   rules and results. The supported native rule target is &RESPONSE_HEADERS.
   Host readback(b"RESPONSE_HEADERS_COUNT") remains unsupported in Rust and must
   not be described as a rule evaluator or native scalar.
2. Existing host collection ordering difference for the keyed input: native resolve
   groups duplicate case-insensitive keys, returning pear/empty/apple; Rust preserves
   host insertion order pear/apple/empty. Observed before and after phases 3/4/5 in
   BOTH Rust revisions. Counts and value multiplicities agree. No blanket ordered
   collection parity claim is warranted.

normalize.py deliberately reports strict entry-order comparison False and separately
asserts exact ordered rule-message labels plus header-value multiplicities. This is
not silently normalizing away a discrepancy. normalized-*.txt keep ordered observations.
Initial disabled-body attempts remain in body-disabled/; they did not demonstrate
phase-4 execution and are superseded by the final shared configuration.

## Checks and limits
C++ build/run and Rust pre/post locked example builds/runs each succeeded independently;
commands.log records each status. Normalization assertions passed. These are paired
author evidence, NOT independent review/verification and not the author's permanent
regression suite. No cargo test, Clippy, fmt, Miri or workspace acceptance claim.
Production delta only adds safe host accessor/docs/test; no dependency change or new
unsafe observed, no changed evaluator/FFI path inferred from the measured delta.
No exhaustive proof of controls, lifetime behavior, MIME handling, arbitrary bytes,
concurrency, all native variables or cross-name order equivalence.

Dependency sources/license metadata and existing published-advisory review were checked
locally via dependency-review-existing.md and dependency-sources-licenses-existing.json;
native Apache-2.0 license included for source excerpts. Both Cargo.lock digests are
identical. No dependencies introduced/upgraded, so no new release-age admission needed.
No fresh online advisory query, cargo audit or cargo deny run; local existing review
is not a current full-graph advisory clearance. Native source digest/archive identity
is recorded, not a claim that unrelated native advisories were evaluated by tests.
