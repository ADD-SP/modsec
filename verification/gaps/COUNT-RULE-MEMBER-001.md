# COUNT-RULE-MEMBER-001: ordinary current-rule member presence counts

Status: implemented, native reference characterized (PR #599 scope only).

## Reproduction and measured behavior

Correction: the earlier POST-vs-GET experiment was not a valid discriminator. A preceding rule's metadata does not establish current-rule member presence. The retained current-rule fixture now exercises each selector on the same ordinary rule whose action metadata is being counted. On v3.0.17, the rule with its own `msg` matches `&RULE:msg @eq 1` (7311); a separate rule without `msg` matches `@eq 0` and sets TX (7312). The `rev` and `severity`-absent rules match `@eq 0` (7313, 7314). Following TX checks (7315–7317) confirm observations independently. Three fresh transactions repeat the exact IDs.

Reproduce using `g++ -std=c++17 verification/reference-regression/rule-member-count-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/countprobe && /tmp/countprobe`. Confirm `pkg-config --modversion modsecurity` reports `3.0.17`. Actual output: `load=7`, then each of `run=0`, `run=1`, `run=2` reports `phase=1 ids=7311,7312,7313,7314,7315,7316,7317,`. This establishes present and absent msg on distinct current rules, absent rev/severity, and repeated fresh-transaction behavior. The earlier POST-vs-GET and output claims are superseded and must not be used. Native emits server-log warnings without a callback; these do not affect results.

The scope is deliberately limited to exact `&RULE:msg`, `&RULE:rev`, `&RULE:severity` on ordinary non-chain rules. No claims for chain rules, dynamic metadata, logdata, bare collection, or other selectors.
