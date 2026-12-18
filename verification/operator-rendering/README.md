# Ordinary operator-bearing diagnostics (T-2686)

Fresh isolated synthetic BLOOM/DRIFT requests, /meadow and /glade, with inert
clover/aster/meadow/arbor labels. No original suites, untrusted data, external
traffic or native modifications. Appendix A archive SHA-256 and pkg-config
version are retained in evidence/provenance.txt; released rule_with_operator.cc
and debug_log.cc match their archive members byte-for-byte. Native stdout records
runtime v3.0.17 identity. Installed public headers/library are used.

## Reproduction

```sh
bash verification/operator-rendering/run.sh
cargo test -p modsec --test message_logging --locked operator_rendering
```

Use inherited Cargo settings. The script creates a fresh private scratch and
adds only a relative debug destination/level to the shared complete rules.conf.
Both clients load once, then create three independent transactions in order,
processing request headers then body. Native evidence spans levels 0/3/4/5/9/13;
the public Rust host example enables RuleProcessing without creating a file.

Before evidence uses the same example/rules on the granted baseline checkout
T-2685 at 5063f4394f583045b6107d2ec508fe14675c446b (verified checkout SHA).
It emits no operator_call/result records. After evidence adds 34 records agreeing
with native entry/result order, operator, configured operand/target, phase,
member reachability and actual result. Stdout separately retains label effects:
clover/aster, no messages, clover/aster. Nothing is inferred about cross-file
native log-callback/debug ordering.

compare.py ignores native timestamps and address-like transaction tokens,
numbers transactions by initialization order, maps REQUEST_HEADERS/BODY to 1/2,
and maps an unnumbered native child to its starter plus a zero-based member index.
It compares all 34 selected records, including false results, and verifies
nonempty evidence and all six native thresholds. Rust trace escapes are decoded,
not dropped. Higher-level native events are retained but not claimed compatible.
The public example and grouped regressions expose the same operator metadata
without interpreting fixture labels. Equality operates on actual numeric inputs,
not label text.

Scope/limits: only ordinary non-multiMatch request-variable streq/pm/eq
pass/SetVar conditions, including chains. Entry is once per reached condition,
not per selected value. No subject values/expanded operands/labels are diagnosed.
Other debug events, selector traversal order, disruptive/control actions, other
operators, body processors and full native wording are not claimed.
Independent confirmation is pending.
