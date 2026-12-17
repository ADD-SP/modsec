# Compound TX pattern and literal exclusions (T-2536)

Offline ordinary synthetic pass/log compatibility QA, through public clients only.
Baseline: `0f389ba454d4e71585332ee991936ebd42269c55` (merged #1213).
Discovery: #1213 public integration comment **7819041041**. `original-min.conf`
preserves its reduced rule verbatim; the assignment/echo fixtures extend the
existing ordinary melon/guava example, not the discoverer's unavailable archive.
No official test inputs, network traffic, instrumentation or native patches.

## Results and design

Native unmodified 3.0.17 accepts the original; baseline Rust rejects line 2,
`invalid TX regex target` (`before.out`, `before.stderr`). Ten accepted matching
configurations execute POST/GET/POST with reused rulesets: 30 transactions per
implementation. Three ordinary syntax-error controls reject on both sides.
`comparison.txt` records admission, ordered public callbacks, retained messages,
message/tag/logdata, phase continuation, intervention and transaction isolation.
Later compiled-rule logdata reads echo/trail; Rust public `tx_get` assertions
independently check the stored bytes. No audit-sink delivery is claimed.

One positive TX name regex plus literal TX exclusions is parsed by the existing
PEG target grammar, then lowered into `TxSelected`. Exclusions filter the owned
candidate snapshot before operator evaluation, preserving existing native-order
candidate replay and final retained projection from #1213. Exclusion placement,
case, missing/exhaustive exclusions, reverse insertion, quoted literal keys and
dynamic metadata have controls. Native retains quote bytes in exclusion keys:
`!TX:'guava'` does not exclude ordinary `guava`. Existing standalone, whole-TX,
negated/empty-negated, typed regex-error and §2.1 tests are retained.

Compound unquoted interior-pipe alternation rejects natively and here; this does
not redefine existing standalone pattern admission. Different positive unions,
regex exclusions, whole-TX exclusions, counts, chains/multiMatch, arbitrary key
syntax, expiry/rehash and other compound families are not established. In
particular `other-family.conf` (TX pattern with !REQUEST_METHOD) is accepted by
native and remains rejected by Rust. It is a separate, explicit residual in
T2536-002, not a matching error control or a closed part of this increment.
T2518-002 plural-action metadata remains separate and unchanged. No production
fruit names, rule IDs or test-specific decisions; no dependency changes.

The native source `src/variables/tx.h::Tx_DictElementRegexp::evaluate` passes
`m_keyExclusion` to `resolveRegularExpression`, corroborating filtering at TX
resolution, before evaluating values. All native runs use the unmodified public
headers/library at /usr/local, with version/runtime and archive hash recorded in
`environment.txt` and raw native output. The local client source is `native.cpp`.

## Reproduction

From repository root, inherited Cargo settings (no RUSTFLAGS override):

```sh
c++ -std=c++17 verification/tx-pattern-exclusion/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/tx-exclusion-native
for f in verification/tx-pattern-exclusion/*.conf; do
  /tmp/tx-exclusion-native text "$f" > "${f%.conf}.native.out" \
    2> "${f%.conf}.native.stderr"
done
cargo run -p modsec --locked --example tx_pattern_exclusion -- \
  verification/tx-pattern-exclusion/*.conf \
  > verification/tx-pattern-exclusion/after.out \
  2> verification/tx-pattern-exclusion/after.stderr
python3 verification/tx-pattern-exclusion/compare.py
cargo test -p modsec --locked --test label_semantics tx_pattern_exclusion
```

The baseline rejection uses the preexisting public `tx_pattern_order` example on
`original-min.conf` (same cargo run command with that example and one input).
Permanent grouped regression: `tests/labels/tx_pattern_exclusion.rs`, selected
individually via the `label_semantics` target. Prior #1213 regressions remain.

## Quality and indirect safety scope

Development targeted tests passed (2 new grouped tests; existing 3 #1213 tests).
Affected library/label_semantics/phase1/collection_state/message_logging run also
passed, including §2.1 and retained regex errors. Exact-head clean-checkout
build/tests/nightly-format/all-target-Clippy are tracked separately in PR job
artifacts; development output alone is not final-head clean-build evidence.

No direct unsafe/FFI/ABI/ownership or dependency change. Actual indirect objects:
`modsec::detector::{detect_sqli,detect_xss,modsec_detect_sqli,modsec_detect_xss}`
in detector.rs, because newly admitted selected values and later TX.echo can
reach compiled detector consumers. Driver notified for dedicated independent
§6.4 assessment and second reviewer. Safe pcre2 APIs remain unchanged; no other
project-written unsafe boundary identified on this selection path. Ordinary
functional checks are not Safety evidence or a security/classification claim.
#1154's bare ARGS_NAMES changes do not overlap this TX compile/filter path;
interaction with that unmerged PR is not claimed tested.

## Mainline reconciliation after initial publication

The initial published head was `b5c849c1f4ffb753b905ee3ffb9eec5cfb16f272`.
Mainline `2eeabec627cc0abfd80c99859902b1dd18b4c5ad` was then imported with
Swarm `merge_base` because #1174 changed an applicable consumer contract, not
merely because main advanced. The net feature delta still only admits/filters
TX pattern plus literal exclusions; the imported detector changes are not a
new detector implementation authored by this increment.

At #1174, `detector.rs::modsec_detect_sqli` changes from three arguments to two;
`detector_abi.c::modsec_detect_sqli` now owns the nine-byte fingerprint array.
Both wrappers' and foreign declarations' borrow/non-retention descriptions were
revised. The four indirect objects listed above therefore require fresh
independent exact-head reports after synchronization. Their inventory remains
four, but the old SQLi output-pointer obligation no longer applies. No new
project-owned unsafe boundary was introduced by the TX selector delta itself.
The imported URL_DECODE change is covered by affected library/phase1 tests.

#1216 changes the scalar identity in the separate singular MATCHED_VAR / NAME
continuation branch of `evaluate.rs`, not TxSelected's candidate filtering.
#1220 changes ordinary host delivery after ordered nolog/auditlog. Both are now
included: message_logging and the TX public-client replay protect observable
readback/retention/delivery; label_semantics protects candidate order. Imported
metadata compilation changes (#1217/#1223) do not alter the target grammar;
full affected and workspace checks are rerun for this integrated revision.
No dependency/lockfile change is made by the feature delta.

Historical Safety comments #7819340406 (with #7819356615/#7819369081 source
corrections) and #7819645882 describe the initial published head only. The
latter supersedes the failed dependency-resolution attempt #7819536923 for its
stated ordinary execution. They must not be represented as tests of the new
bridge/declarations. #7819340406 constructs transactions inside scoped workers
and separately borrows request backing in the caller. In #7819645882's
published excerpt, a Request and Arc clone move to a worker, which constructs
and drops a Transaction there: this is not transfer of an already constructed
Transaction. Neither record is evidence of actual Transaction ownership
transfer across a thread boundary. The corrected #7819369081 base64 still
visibly contains whitespace; the recorded hash and executed source must be
reconciled by its author rather than silently repaired here. These limitations
are retained, not converted to author-provided Safety clearance.
