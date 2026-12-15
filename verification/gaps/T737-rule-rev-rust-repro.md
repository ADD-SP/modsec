# T-737 paired Rust reproduction

Synthetic local-only Rust public API reproduction. The exact same source file was run against the PR implementation and baseline `a4da662316f3229dfedddd1c1b2178cc9b63ddc6` (exported with `git archive`; no edits to Rust production sources). The native counterpart is `T737-rule-rev-probe.cc` with raw result `T737-rule-rev-native-raw.txt`.

Commands:

```sh
cargo run -p modsec --example t737_paired --locked > /tmp/T737-rust-current-raw.txt 2>&1
# At a4da662: git archive a4da662316f3229dfedddd1c1b2178cc9b63ddc6 | tar -x -C /tmp/t737base
cp crates/modsec/examples/t737_paired.rs /tmp/t737base/crates/modsec/examples/
(cd /tmp/t737base && CARGO_TARGET_DIR=/workspace/target cargo run -p modsec --example t737_paired --locked > rust-baseline-raw.txt 2>&1)
```

The retained transcripts preserve the entire generated rule source, load result, and GET/POST/GET marker and logdata observations for all four exact spellings and absent/7/007/Pear revision labels. Comparing baseline and fixed: baseline macro readbacks are empty; fixed `%{RULE:rev}` reads the current rule's label, with absent remaining empty. The prior matching rule's revision is not inherited, POST emits no marker, and the subsequent GET behaves as the first. The Rust harness omits RULE:id because baseline public setvar RHS rejects `%{RULE.id}`; official C++ probe retains that control, so fixture parity is not exact on this dimension. Rust observations are public message/logdata records; this does not claim private internal state equivalence. No independent official probe rerun in this reproduction.
