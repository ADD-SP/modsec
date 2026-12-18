# Public main #1418 composition

Exact tested merge b54bf618d44588a75342723bc683e5e5fa8bc729 integrates public
main 270d4cc2270863b5869673c6d89308304c91c646 without textual conflicts.
Both original evidence sets, prior conflict resolutions and redirect regression
remain. Main evaluation, body submission, candidate effects, IP counts and
transformation-round changes are included in actual tests, not assumed correct
from a clean merge. No additional implementation change is made here.

Job job-0000000000005099: inherited configuration, CARGO_NET_OFFLINE=true,
locked affected build PASS; message_logging310 PASS; default_action_groups81
PASS (2 pre-existing ignored, not credited); replay12 PASS; Python69 actual
known-answer/negative/fault controls PASS; workspace including section2.1 and
doctests PASS; workspace all-targets Clippy -D warnings PASS; nightly fmt PASS.
Commands, versions, independent step outcomes and original input/expectation/raw
paired frames are in checks.tar.gz. Artifact 41f3cfb3-a1f1-489f-bf21-f451df3d21a2,
SHA256 4cf041320a8f08e71af73e2a0117476004e1869b37957bbe7024e51fb1d7a726.

Clean=true container, target initially absent, no preheat/shared sccache: locked
offline affected build PASS15.62s with existing public registry cache/index only.
Supply recipe: main1411/clean-build.md and PR comment7839630950. Clean log
artifact2663537b-e20e-4c06-bc7a-ec923046213a SHA256
40b125bcde55322023cc451a74dae923051cc1c9d68431a1b23f632d9c3d8d22.
Clean environment flags are recorded, not overwritten. Separate local commands
`CARGO_NET_OFFLINE=true cargo rustc -p modsec --lib --locked -- -D warnings`
and `CARGO_NET_OFFLINE=true cargo rustc -p modsec-reference-regression-replay --locked -- -D warnings`
PASS; build-warnings.log preserves results (same exact code revision).

Original server native6/Rust5+1 existing debug failure, exit1; original audit
native8/Rust8 PASS, exit0. Both inventories retain780 records; holds/unselected
cases are not credited. Every comparison remains partial/held, not full log
equivalence. All earlier failures retained. Runtime/body-parser/intervention
records and arbitrary operators/chains excluded. No gap closure; section2.2 NOT
met. No own dependency/lockfile/unsafe addition; integrated main's changes remain
subject to independent current-head direct/indirect assessment. Final commit
adds evidence/docs/gap only and reuses identical tested code.
