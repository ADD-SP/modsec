# Detector-contract baseline integration

Swarm `merge_base` imported main `2eeabec627cc0abfd80c99859902b1dd18b4c5ad`
into `c4d919f368b99eb33680f6be1d78a24cb9f95262`. Their common ancestor is
`f23f5629d24da2a282ec54f8665e2473288406a8`; integration commit is
`6ab726ada7e2311d420a7bdd19a8530318a2c072`.

There was exactly one conflicted file, build.rs. The true conflict combines
A2's removal of the CXX collection-order build with #1174's C compiler trace.
Resolution retains main's mutable cc builder, detector translation unit,
compiler/provenance trace and compile call, but does not restore the removed
CXX bridge/build dependency. No unrelated evaluator hunks were hand-carried.
The merged detector.rs, detector_abi.c, compile.rs, statement.rs and operators.rs
are byte-identical to imported main. Thus #1174's private fingerprint storage,
integer-result ABI/error mapping and slice contracts, #1217's quoted labels,
and #1223's component/public admission separation remain intact.

Inspect independently:

```sh
git merge-base c4d919f 2eeabec
git diff f23f562 c4d919f -- crates/modsec/build.rs
git diff f23f562 2eeabec -- crates/modsec/build.rs
git diff 2eeabec HEAD -- crates/modsec/src crates/modsec/build.rs
```

Actual net scope remains the safe-Rust A2 collection-order bridge replacement
and bare-name occurrence grouping, not the historical PR body. Existing
clean-room provenance, portable GNU constants/width policy, complexity/storage
bounds and byte-exact physical duplicate/case/spelling invariants in
collection-order-model.md remain unchanged. No dependencies were introduced or
upgraded. The earlier public residual #7819637063 remains separately disclosed;
this integration does not repair or hide structured callback differences.

## Section 6.4 inventory and evidence boundary

Relative to the preceding published head, main directly changes
`modsec::detector::detect_sqli`, `modsec::detector::detect_xss`, and their private
foreign declarations `modsec::detector::modsec_detect_sqli` and
`modsec::detector::modsec_detect_xss`, backed by the corresponding project C
bridge functions in detector_abi.c. All four are indirectly reachable through
A2-ordered collection evaluation and the compiled operator callers. No new
unsafe impl is introduced. Removed header bridge objects remain removed, not
reintroduced by the conflict resolution. Other retained wrappers/contracts
are unchanged by the actual net A2 diff. Both the changed contract and new head
invalidate reuse of the old detector Safety reports as current-head evidence.
Driver must arrange new independent exact-head per-object Safety; author
ordinary checks are not a substitute. No raw/unsafe or security tests are run
by the author.

Build, selected locked normal/boundary/error regressions (including section
2.1), nightly formatting, all-target Clippy, and finite public-API native/Rust
fruit observations will be recorded separately on the published exact head.
Prior assessments remain historical evidence only in their unaffected scope.
No universal compatibility, safety, cross-ABI or randomized claim is made.

## Subsequent clean main synchronization (#1225)

A fresh required Swarm `merge_base` imported main
`a319aa329aed2a847650fc1bef9d2a0eedb94423` into the preceding published
`7ead31f0e288ab86a460fb210fac82018e5c2732`, producing merge
`268c242ca5e706a82d347fe961423a5bb847e1d1`. Common ancestor is `2eeabec`.
There were no conflicts or manually carried hunks. Main's ordinary diagnostic
metadata, level-9 host observations and grouped host-debug regressions are
preserved. The actual net A2 production diff against this imported main still
replaces collection ordering and occurrence grouping; it does not implement
#1225 or modify its diagnostic eligibility/removal contracts.

The four detector objects and corresponding C bridge listed above remain the
indirectly affected section 6.4 inventory: collection ordering determines their
candidate subjects. Detector source, C bridge and ABI/build contracts are
unchanged since `7ead31f`. #1225 adds no unsafe object or unsafe implementation;
its safe diagnostic trace does not add a new native call path. Existing other
wrapper contracts remain unchanged. Exact-new-head independent Safety is still
required; the preceding foreign-declaration report's evidence-insufficient
finding is not resolved by this integration or by ordinary tests. No Safety
waiver or proof is claimed.

Affected checks include the grouped host-debug diagnostics alongside collection,
request-name, TX, header/response and slash regressions and section 2.1. Commands,
versions, separate outcomes and finite paired observations are retained in the
published check archive. Earlier unaffected checks retain only their original
scope and configuration. No dependency versions change in this synchronization.

## Diagnostic early-return review follow-up

Review #6399700294 proposed that deny reaches the terminal removed-rule flush.
The outer source-order loop has no `break`: its deny and redirect actions return
`Ok(Outcome::Deny { .. })` / `Ok(Outcome::Redirect { .. })` directly. The `break`
statements belong to nested predicate/action scheduling, not that loop. The
new grouped host-debug regression
`configured_removals_stop_at_interruption_and_flush_on_natural_completion`
uses ordinary GET/POST/GET transactions with removed rules before and after a
POST deny. It asserts the earlier skip remains visible, the later skip is absent
on interruption, both appear on natural completion, and transaction association
is retained. No production change was needed; this is an exclusion test, not a
confirmed compatibility Gap or a Safety test. The four-object indirect detector
inventory above is unchanged. Exact-new-head independent Safety remains required.
