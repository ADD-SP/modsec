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
