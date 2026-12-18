# TX-REGEX-MULTIMEMBER-CAPTURE-001

- Category: semantic difference (fixed; independent recheck pending)
- Scope: ordinary positive `SecRule TX:/.../ "@rx ..."` with `capture` and more than one matching TX member.
- Baseline SHA: `dc1a9192628e9f8796a17d3f9192668953370b86`.
- Fix under test: `6a7118cfebdf8bed84dc1e3a690617731f06e405` plus the regression follow-up.

## Reproduction and observation

Use the benign rules in `tx-regex-multimember-capture.conf`: a SecAction creates `orchard_a=APRICOT` followed by `orchard_b=GUAVA`; an ordinary regex-selected TX rule matches both values, captures, and writes `%{TX.1}` to its initial rule logdata; subsequent phase-2 rules test public `TX:1` readback. The unmodified public ModSecurity v3.0.17 API produced `208842|GUAVA|selected` and `TX1=GUAVA`. Reversing the two `setvar` assignments (run `tx-regex-multimember-capture-reversed.conf`) produced `208842|APRICOT|selected` and `TX1=APRICOT`; thus selection is the final matching member in enumeration order, not a fixed lexical value.

The pre-fix engine selected the first matching member: on the original input its capture was `APRICOT`, contrary to the native result. The retained regression now asserts both original and reversed order, initial logdata, public readback, and later-rule visibility.

Commands (in the repository root, with v3.0.17 installed as in the project image):

```sh
g++ -std=c++17 verification/gaps/tx-regex-multimember-capture-probe.cpp -o /tmp/txcap/probe $(pkg-config --cflags --libs modsecurity)
/tmp/txcap/probe verification/gaps/tx-regex-multimember-capture.conf
/tmp/txcap/probe verification/gaps/tx-regex-multimember-capture-reversed.conf
cargo test -p modsec --test label_semantics --locked pattern_selected_tx_regex_publishes_capture_from_final_matching_member -- --nocapture
```

The baseline failure was reproduced by adding the permanent test to a detached checkout at the baseline SHA and running that cargo command; the observed first capture was `APRICOT` where the native-order expectation was `GUAVA`. Existing neighboring regressions cover misses, a single selected TX value, no `capture`, negated selection, and transaction-local state. This report does not claim exhaustive regex/TX compatibility or independent verification.
