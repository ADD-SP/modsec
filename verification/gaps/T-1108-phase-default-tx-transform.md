# T-1108: explicit phase-1 default transformations and TX

- **Category/status:** semantic discrepancy; fixed in PR #621.
- **Scope:** ordinary `TX:fruit` subject, explicit phase 1, lowercase default transform; no implication for implicit phase selection or action ordering.
- **Original failing revision:** `f3345add` (the late-declaration reproducer was added there). The Rust regression `tx_transformations::explicit_phase_one_default_transform_declared_after_rule_is_applied` observed `TX.matched == None` when `SecDefaultAction` followed the rule. The corrected revision under test is `4c3b04de99f47c50a841a41c3999d1238e7c96b0`.

## Public regression and behavior

`crates/modsec/tests/tx_transformations.rs` exercises a phase-1 seed action setting `TX.fruit=ApPlE`, followed by a conditional `TX:fruit @streq apple` rule setting `TX.matched=yes`, with `SecDefaultAction "phase:1,pass,t:lowercase"` declared after that rule. The test asserts the match marker and confirms the stored original remains `ApPlE`; thus it distinguishes transformed comparison input from mutation of the TX value. The neighboring early-declaration test verifies the same behavior when the default precedes the rule, while a `t:none` rule observes the original value.

## v3.0.17 measurement

Source: unmodified local `/opt/modsecurity-3.0.17` (the supplied reference build), using the participating Engineering probe archive `T-1108-native-fruit-probe.tar.gz`, SHA-256 `4c966cc3616d6df8e6312addc44ae3dbdf9342501ee18cef54b4ac1030672bd5`. The archive contains all fixture configs, probe source, raw stderr, and `summary.tsv`. The probe uses ordinary synthetic fruit strings, conditional TX `@streq` rules, and distinct phase-1/phase-2 cases; no external traffic.

Reproduction command used by the probe: `g++ -std=c++17 -O2 fruit_probe.cpp -o fruit_probe $(pkg-config --cflags --libs modsecurity)` followed by `./fruit_probe fixtures/*.conf` (run from the probe directory against the v3.0.17 install).

Observed early and late phase-1 controls agree. For inherited lowercase default, both recorded `TX:fruit=ApPlE` and matched the `apple` condition (marker/readback `lower=banana`); in the late phase-1 row the observable matched marker was present. `t:none` reset preserved the original-case conditional; appended `t:uppercase` ran after inherited lowercase and yielded the expected uppercase-match path. Distinct phase-2 controls did not inherit the phase-1 default. These outcomes support resolving the applicable explicit phase default independently of declaration position. Native source excerpt also shows default transformations executed before rule-local transformations unless `t:none` suppresses them.

## Reproduction and verification

- Native archive command/provenance and raw observations: as above; archive SHA pins the supplied evidence.
- Rust focused check: `cargo test -p modsec --test tx_transformations` (8 tests) and `cargo test -p modsec --test ordinary_transformations` (5 tests), on `4c3b04de99f47c50a841a41c3999d1238e7c96b0`; both passed according to the author run.
- The former failure is preserved as the test input; no production test-specific behavior is used.
- Remaining full workspace/build/Clippy/format checks are reported in the PR verification section.
