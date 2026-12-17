# Positive TX pattern order (T-2518)

Offline ordinary synthetic pass/log compatibility QA only. No official corpus,
network traffic, native patches, instrumentation, dependencies or unsafe Rust added.

## Reproduction and observations

Baseline: 0d5f20a27244565e12512e84fd579a746e9b4f8e. Public discovery:
PR #1206 comment 7817785777 at 664990acaf88887cc9ebf93dfe6aa3e7e1025bff.
The discovery archive could not be downloaded (artifact unavailable); the
minimized input reconstructs its published melon/guava description, with local
IDs and messages. It is not claimed byte-identical to the unavailable archive.
The exact prior whole-TX public fruit control is preserved as legacy-control.conf.

min-selected.conf demonstrates three separate observations:
- Native successfully visits melon=papaya then guava=lychee. Source resolution
  and the extended fruit.conf action trail corroborate this candidate order.
- Per-success actions leave echo=lychee. Baseline Rust visits lexical guava then
  melon and leaves echo=papaya.
- Native retained selection logdata is TX:guava|lychee. Baseline Rust reports the
  same text accidentally, while its later echo message disagrees. Matching the
  selection message alone therefore does not demonstrate correct action replay.

18 configurations, 54 transactions per implementation (POST/GET/POST with reused
rulesets), accepted on both sides; headers continue, no native intervention.
before-comparison.txt contains 8 differing configurations; after-comparison.txt
contains zero. Compare retained transaction messages, tags and ordered public host
callbacks independently. Rust's audit-filtered retained_messages() is printed
separately, not substituted for native m_rulesMessages. Actual audit-sink delivery
is not tested. Finite scope, not proof of general compatibility.

Variants: reversed creation, colliding key hashes (ifg/fig), update without moving,
delete/recreate, operator-filtered selection, one/zero selected names, whole-TX
controls, dynamic message/tag/logdata and transaction isolation. The dynamic
whole-TX control also exposed an existing first-vs-final message/tag projection;
the same final-metadata correction covers it. All raw before/after and native
outputs are retained. The baseline regression run fails all three added tests.

## Rationale and correction

Read released src/collection/backend/in_memory-per_process.cc:
resolveMultiMatches (148+) and resolveRegularExpression (195+) both prepend
unordered-map traversal results. src/variables/tx.h delegates directly to these.
Therefore positive regex-selected TX must use the existing bucket-group snapshot,
not BTreeMap lexical iteration. Successfully matched contexts stay ordered for
action replay; standalone ordinary retained message/tag/logdata uses the final
successful context, separately from the singular condition context. No literal
fruit name or rule ID appears in production selection logic.

Negated selectors (including empty negated selection) are unchanged. Rehash
beyond the existing 1000-entry reserve model, expiry, other standard libraries,
capture, chain and multiMatch metadata remain outside this comparison. Existing
regressions are retained; no general capture/chain compatibility claim is made.
#1154 author was notified of the concrete evaluate.rs overlap; no collection_order
callers were changed.

## Commands

Run from repository root, inherited Cargo settings:

    g++ -std=c++17 verification/tx-pattern-order/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/tx-pattern-native
    for f in verification/tx-pattern-order/*.conf; do /tmp/tx-pattern-native text "$f" > "${f%.conf}.native.out" 2> "${f%.conf}.native.stderr"; done
    cargo run -p modsec --locked --example tx_pattern_order -- verification/tx-pattern-order/*.conf > /tmp/tx-pattern-after.out
    python3 verification/tx-pattern-order/compare.py /tmp/tx-pattern-after.out
    cargo test -p modsec --locked --test label_semantics tx_pattern_order

Before outputs used the baseline evaluate.rs byte-for-byte with these same
public client and regression sources, then restored the correction; the new tests
exit 101 on baseline and pass after. before.out is the first minimized replay,
before-all.out the final complete baseline replay. compare.py is deliberately
limited to these three-rule fixtures (load count 3), with baseline failures as
its negative known-answer check. It normalizes only Rust Option wrappers.
Native raw outputs contain no normalized transaction IDs; callbacks print only
stable semantic fields. environment.txt records archive/source/library checks,
compiler and runtime versions. 456 released .cc/.h files were compared unchanged;
installed and source-build library hashes match.

Permanent tests live in labels/tx_pattern_order.rs under label_semantics.
Normal/boundary/error adjacent coverage is in whole_tx, selector and loading
tests; §2.1 is retained in phase1. Exact-head build/test/fmt/Clippy evidence will be
reported separately on the PR. No changed dependency or FFI contract; safe
snapshot ordering/metadata selection changes do not alter regex FFI arguments,
ownership, lifetime, concurrency or callback contracts. No directly or indirectly
affected §6.4 object was identified.

### Existing plural-macro assertions

The exact-head affected-suite run found two old assertions combining
MATCHED_VARS_NAMES and MATCHED_VAR_NAME that pinned the singular name to the
first candidate. Public native replay of the unchanged test inputs (plural/)
instead retains fruit_kiwi|fruit_nectarine, including the update-action path.
Only the singular expectations are corrected; plural assertions remain intact.
Commands: run the native client above on plural/*.conf and the Rust example on
the same files. Raw native and Rust results are in plural/. Native accepts three
ordinary rules or four updated rules (including the nonmatching rule).

These extra inputs also expose a separate remaining plural-name action-write
difference: native copy=TX:fruit_kiwi, Rust copy=TX:fruit_nectarine. Retained plural
metadata agrees. This is NOT counted among the 18 matching configurations, is
not fixed here, and is tracked as T2518-002. Existing copy assertions are kept;
this increment does not claim general plural-action compatibility.
