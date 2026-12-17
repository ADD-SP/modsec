# Ordinary rule-processing debug evidence

Author-side offline benign QA against unmodified ModSecurity 3.0.17. No
production native dependency, native edits, official inputs or drivers,
instrumentation, external inputs, sensitive data, or traffic. Garden rules
are in memory on both sides. The fixed native `garden.debug` filename is
created only under `mktemp -d` private scratch and removed on exit.

From the repository root:

```sh
bash verification/ordinary-rule-processing/run.sh
python3 verification/ordinary-rule-processing/normalize.py
cargo test -p modsec --test message_logging --locked host_debug
```

The script records narrowly allowlisted versions/archive hash, public native
return/log/retention output, native original diagnostics, and public Rust
`Observer::on_debug` output separately from `on_log_delivery` and retention.
Normalization removes native timestamps, maps fresh transactions to ordinals
1/2/3, and compares only `(transaction, phase, rule, result-or-reason)` in
original debug order. No diagnostic is inferred from a log or retained record.
Six configured skip reasons and three neighbor results compare equal; the
actual log/retained channels each have two fern records, separately asserted.
Native's numeric phase result 1 and Rust Continue are success projections.

`rust-before.raw` was captured from exact assigned baseline
`38e263ebe1d25c0c4ece2cc1f01225ca5fb36467` in a separate scratch checkout,
using the same fixture and example with `RuleProcessing` replaced by `Audit`
(the highest host threshold available there). Reproduce by copying the example
and fixture to that checkout, replacing only that enum variant, then running
`cargo run -p modsec --locked --example ordinary_rule_processing`. No baseline
level 9 exists, so this is explicitly a missing-capability comparison, not a
same-level claim. No reasons occur in the baseline; retained/log outputs match.

Paired scope is three fresh GET/POST/GET phase-one transactions and configured
tag exclusion with an active neighbor. Tests additionally cover ID/message
exclusion and phases 2/3/5, but these are not additional runtime native paired
claims. Full native debug wording/values/counts, control/chains, repeated
native evaluation, and cross-channel timing parity remain outside scope.
The parent debug gap is not closed. See the structured gap entry
`verification/gaps/ORDINARY-RULE-INAPPLICABILITY-DEBUG-001.md`.

Build command for the native client:
`g++ -std=c++17 -Wall -Wextra -Werror verification/ordinary-rule-processing/native.cpp $(pkg-config --cflags --libs modsecurity) -o <private scratch>/native`.
Runtime uses `LD_LIBRARY_PATH=/usr/local/lib` only. Stable Rust uses inherited
Cargo settings, locked dependencies and no flag overrides. Recorded source
archive hash matches Appendix A. No dependencies changed.
