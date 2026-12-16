# RULE-LOGDATA-SETVAR-TX-001

- Category: semantic difference (ordinary non-chain SecRule assignment)
- Status: implemented; independent verification pending
- Discovery: T-1763, from public residual #864 comment 7767166715 and #881 comment 7767467273; baseline `34b879e6d38ce3f68801d3778745a813649f2319`
- Scope: declaration-time `logdata` consumed by `setvar:TX.copy=%{RULE:logdata}` or lowercase dotted alias for ordinary SecRule. On this path a missing TX macro in declared logdata expands to empty, preserving a present-empty TX destination. Does not change generic missing-variable rules or action order.
- Root cause: ordinary assignment expansion used strict RHS macro handling for canonical colon spelling, unlike the measured native message-template interpolation used by the dotted alias.
- Fix: route both lowercase aliases through the existing missing-TX-as-empty message interpolation only when the caller is an ordinary rule. SecAction and other contexts retain their prior paths.
- Regression: `crates/modsec/tests/rule_logdata_colon_copy.rs`; existing `current_rule_dynamic_logdata.rs` controls remain intact. It asserts hit/miss, absent versus present-empty, surrounding literals, prior and subsequent action effects, later phase use, retained messages and Observer events.
- Evidence: all physical inputs, C++ source, fixture generator, unchanged-public-v3.0.17 provenance, original/replay native results and Rust before/after outputs are in `verification/gaps/T-1763/`. SHA-256 and detailed limits/provenance are in `REPORT.md` and `provenance.txt`.
- Measured native result: exact public kumquat rule hit writes present-empty TX.copy; primary logdata and phase-1/phase-3 readbacks remain empty; the phase-3 presence witness fires. Misses leave TX.copy absent. Present and surrounded templates and ordered before/after effects agree. No claim beyond listed fixtures.
- Separate case residual: uppercase member `RULE:LOGDATA` remains distinct from lowercase `RULE:logdata`; native uppercase-control case yields present-empty copy despite a present nonempty source, and Rust also returns present-empty TX.copy. This is a separate measured case-sensitivity control and regression; this patch does not case-fold members.
- Known neighboring issue: inherited `dotted_rule_logdata_assignment_keeps_missing_match_strict` assertion was already reported failing on main after #881 by public comment 7767924118; it is preserved and not weakened. Its failure is not attributed to this patch. Current canonical behavior is tested with independent fixtures.
