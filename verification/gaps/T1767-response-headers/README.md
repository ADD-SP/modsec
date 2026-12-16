# T-1767: early visibility of attached response headers

This record documents a bounded first-stage behavior correction, not a broad compatibility claim or Gap closure. A participating designer (agent-4225) measured ordinary ModSecurity v3.0.17 public C++ API behavior with inert synthetic fruit labels, local transactions, and pass/log rules. Exact source, commands, generated fixtures, captured raw output, normalized output, environment allowlist, source excerpts, license, and limits are retained in `native-original/` and `native-paired/`. The two source-only archives were SHA-256 verified before extraction: `d61507ac54cddea81f5d4f71e9bdd981c297474d4944eae7f52aea79b8c380a7` and `8b10bece34921b66c312a4b9f3f8f939fe957a0942340303277415c34be3722d`.

## Native observations

Reference: upstream ModSecurity 3.0.17, local release archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; observed 2026-12-16. Allowlisted versions: g++ 14.2.0, Python 3.13.5, runtime libmodsecurity 3.0.17. Exact reproduction: in the supplied `kon-modsec:swarm-v2` image with that installed library, `cd native-original && sh reproduce.sh`, and equivalently `cd native-paired && sh reproduce.sh`. The second fixture adds separately asserted total/named count copies. Both commands compile only the retained benign standalone client with `-std=c++17 -Wall -Wextra -Werror`, run it against the rules, and run the included semantic assertions. No traffic, instrumentation, bodies, security tests, or production dependency was involved. The input uses loopback labels only; it creates no socket. The response callback arguments only advance phase 3 and are not observed as scalar values.

The native exact input attaches (in order) `X-Fruit: apple`, `Content-Type: text/plain`, `X-Fruit: pear`; an empty-value case is separately tested. Counts (total/named) and names counts agree: pre-attachment values are 3/2 in phases 1, 2, 3; attachment after phase 1 is 0/0, 3/2, 3/2; attachment after phase 2 is 0/0, 0/0, 3/2; no attachment remains 0/0; attached empty is 1/1. Exact values are `apple`, `pear`, `text/plain`; names are `X-Fruit`, `X-Fruit`, `Content-Type`. Duplicate values retain within-key order, but the native multimap iteration output is not global insertion order for interleaved keys. TX copies made in a phase read back consistently later and prior copies do not change. Callback and retained public rule messages agree for these fixtures. All raw output and normalized assertions are preserved in the two directories.

Earlier public issue evidence #889 reported pre-attached `X-Note` plus `Content-Type` visible as native count 2 but Rust early count 0 (native rule 981107/981207 versus Rust 981106/981206). The corrected observed paired fixtures show the general attachment-time rule; the test suite specifically asserts that attachment between phases changes phase 2 only and does not retroactively alter phase 1.

## Rust evidence at the original implementation head

At source checkout `3acef35345453dbc80c930cce1b6514f822405ca`, ran:

```
cargo test -p modsec --test early_response_headers --locked
```

Observed `3 passed; 0 failed`: `attached_headers_are_available_to_phases_one_and_two_only_after_attachment`, `attached_collection_counts_follow_attachment_time_without_retroactivity`, and `preattached_header_collection_is_visible_in_phase_one_and_empty_is_distinct`. The Rust fixture in the first test supplies the same three byte headers and order as the paired native fixture through the safe transaction API; the second exercises phase timing and total/named counts; the third checks builder-provided headers and distinguishes an empty slice from no attachment. These are engine regressions, not a byte-for-byte replay of the native SecLang fixture. Native and Rust raw outputs must not be conflated. Native pre-fix behavior and corrected Rust behavior are independently documented, not represented as a Rust before/after paired capture.

`cargo +nightly fmt --all -- --check` passed on that checkout. These commands were not clean-build, workspace, Clippy, or §2.1 evidence. An inherited unrelated `current_rule_dynamic_logdata` strict test failure belongs to T-1764; preserve it and do not count it as covered by this record.

## §6.4 affected-object inventory (candidate at 3acef353)

No project-authored `unsafe` code was added or modified in this increment. Paths requiring Safety Agent disposition because they are directly or indirectly in the read/evaluation path:

* `crates/modsec/src/fields.rs`: `Request::with_response_headers`, `Request::response_headers` (safe borrowed attachment storage and presence).
* `crates/modsec/src/variables.rs`: response-header variable resolution and response header/name projection (`headers`, `header_names`), named and total count lookup; `header_indices` and `collection_indices`; `modsec_header_indices` extern declaration and unsafe call. The matching native entry/helper is `crates/modsec/header_index_order.cpp`, plus its existing build integration and pointer/length/order helper. These unsafe/FFI objects are pre-existing but the collection projection is transitively exercised by this change. Review must follow its reachable effects, not infer safety from this functional test.
* `crates/modsec/src/lib.rs`: `Transaction::attach_response_headers`, response-header safe readback/count accessors, phase-1/phase-2 evaluation and transaction construction. Builder and transaction API paths retain borrowed input; no lifetime or thread contract was intentionally changed.
* `crates/modsec/src/target_list.rs`: target expansion can resolve response headers, indirectly reaching the same variable projection.

The existing detector wrappers/extern and C shim are unrelated to this change's reachable path; no detector objects are included in the affected-object inventory.

The inventory is a scope declaration, not Safety evidence. No §6.4 conclusion is claimed here. Independent current-head reports must identify every affected unsafe function/block/impl and report measured legal-call scope, or explicitly identify that none apply; unreviewed evidence blocks merge. No change is claimed for response scalar/status/protocol/body publication, tag or ById scopes, or phases 3+.

## Limits

Only the stated ordinary text labels, supported ordinary selectors/counts, two attachment routes and phase 1/2 timing are claimed. Native dossier documents phase 3 read visibility, but this change makes no new claim of phase 3+ semantic changes. No invalid phase ordering, byte-edge, concurrency, unrelated scalar, broader selector, or hidden corpus case was run. This is participating-author-side observation, not independent verification or Safety review. Native source's published advisory excerpt is not an exhaustive present-day audit and no advisory behavior was exercised.
