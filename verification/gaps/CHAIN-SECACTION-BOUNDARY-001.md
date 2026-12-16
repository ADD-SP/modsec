# CHAIN-SECACTION-BOUNDARY-001: independent SecAction after an open ordinary rule

- Category: semantic difference (rule loading and execution)
- Status: fixed locally; independent verification pending
- Scope: an ordinary chain starter followed immediately by one or more literal `SecAction` rules
- Discovery report: merged PR #876, public comment #7765211262; original `interrupted.conf`
- Related record: `CHAIN-TERMINAL-EOF-001` covers a different terminal-EOF condition and is not closed or subsumed here.

## Observation and evidence

The reported v3.0.17 observation accepts the shared text source containing an ordinary chain starter and a following independent literal `SecAction`, enrolls two one-member groups, and attributes/logs the second rule's label. The Rust implementation at `f457f99a5c80714e79eedddd9388f4ca477da492` rejected it as an unterminated chain. The participating public-client replay and exact native/Rust readbacks are being attached to this record; until present, this summary is limited to the granted observation and the local regression, not a claim of independently reproduced parity.

The test suite retains the former rejection tests' meaningful malformed cases: a pending ordinary starter followed by another ordinary rule remains rejected, as does the distinct dangling-start case already covered by the terminal-EOF regression. Both previously conflicting `SecAction` rejection assertions (in `chained_rules.rs` and `enrolled_chain_extent.rs`) contradicted the observed public-native result; neither was silently deleted. Each is replaced by a substantive positive assertion of one-member starter enrollment, independent action enrollment and hit/miss TX effects. The malformed-followed-by-ordinary cases remain explicit errors. No unrelated errors/assertions are relaxed.

## Implementation and limits

The compiler accepts this boundary only when the pending ordinary rule is followed by a tail consisting exclusively of literal `SecAction` rules. It makes the starter an ordinary one-member executable group and suppresses only the starter's chain-terminal message/log delivery; starter TX effects remain. It does not accept an intervening ordinary rule, continue a chain across separately loaded sources, or generalize to arbitrary directives/rule types. A completed chain followed by an action and later ordinary rules remains an ordinary completed chain, not this special boundary.

Permanent tests assert ordered group enrollment, hit/miss effects, independent action effects and fresh transaction isolation. Exact supported variants, native observations, commands, environment and raw output will be appended from the independent replay before publication. No FFI or unsafe code is changed or newly reached.

## §5.5 lifecycle

The original input and measured native/Rust observations are retained with the report; this record has a stable ID and links the counterexample, root cause and implementation. The semantic difference is fixed locally but remains open pending independent replay and review. The regression is permanent. Do not close this record until the independent replay confirms loading, ordered enrollment and hit/miss observable TX/log behavior, then append the tested SHA, commands, results, limits, PR and independent conclusion. If a variant differs, preserve that as a separate linked counterexample rather than broadening this fix silently.
