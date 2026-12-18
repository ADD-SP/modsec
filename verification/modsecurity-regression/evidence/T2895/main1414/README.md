# Public main #1414 composition

Integrated public main eecb8fbc61bafca2ddfd554747dc799191f21940 in merge
72d74452153e5fab87634f1ebbe7e914a56b70c2 without textual conflicts. Both
original evidence sets and prior resolutions/regressions remain. Main audit
availability changes are included, not assumed correct from textual merge.
Exact tested revision: 231ff460ff8160e29826efd6a106b4f4d54d2390.

Job job-0000000000005097, inherited settings, CARGO_NET_OFFLINE=true:
affected locked build PASS; message_logging309 PASS; default_action_groups80
PASS (2 existing ignored, not credited); replay12 PASS; Python69 known-answer,
negative and fault controls PASS; workspace including section2.1/doctests PASS;
workspace all-targets Clippy -D warnings PASS; nightly fmt PASS. Commands,
versions, separate outcomes and raw paired inputs/expectations/frames are in
checks.tar.gz; structured summary is summary.json. Artifact
97fcbcca-b5b0-4b9a-a7ed-ccfb9d97bbff SHA256
6ca5aafd0a6a3441de52355ad88a83d777b4949538685f477fdf581297d79b49.

Clean=true, no target initially, no preheating/shared sccache: offline locked
build PASS using public registry cache/index supply only, recipe in main1411/
clean-build.md and public comment7839630950. Clean-build.log records exact SHA,
versions, flags, supply hash and build result; separate library/replay cargo
rustc -- -D warnings checks also PASS without replacing inherited flags.
Artifact d1a99ff2-354e-4dea-9a1d-bd19fcaa3f20 SHA256
9e2709f74f0bb5b344a16fbe7b4e3f6d291f0c9eaf2b88cf859d17e406cc5afc.

Original server result remains native6/Rust5+1 existing debug failure, exit1.
Original audit result is now native8/Rust8 PASS, exit0 after main1414 integration,
not T-2895 alone. Earlier failures remain preserved. Each inventory retains780
entries; holds/unselected cases are not executed or credited. All comparisons
remain partial/held, not complete log equivalence or gap closure. Section2.2 NOT
met. Runtime/body-parser/intervention records and arbitrary operators/chains
remain excluded. No new dependency/lockfile/unsafe delta from this composition;
independent current-head direct/indirect safety assessment still required.
Final evidence-only commit reuses identical tested code.
