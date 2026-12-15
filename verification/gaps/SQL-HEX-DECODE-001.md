# SQL-HEX-DECODE-001: missing public transformation mapping

- Category/status: functional gap; fixed in PR #318, independent verification pending.
- Scope: public transformation-name resolution, byte transformation and SecLang rule dispatch for `sqlHexDecode`. This record makes no claim about untested edge cases or full upstream compatibility.
- Discovered at: `2253424f35fa787db1dfa27401c3043abe31f519` (before the implementation in PR #318).
- Evidence: before the fix, the public enum/dispatch had no `sqlHexDecode` variant; the checked-in unit-replay row `transformations:transformations/sqlHexDecode.json#0` was recorded as `unsupported_transformation` / `not_asserted` (adapter result, not an engine output). The preserved case represents the ordinary label mapping `0x414243` → `ABC`; it is cited as historical fixture evidence only.
- Expected and independent reference: unmodified local ModSecurity v3.0.17 transformation mapping and implementation (`src/actions/transformations/transformation.cc`, `sql_hex_decode.cc`); ordinary synthetic input `0x414243` maps to bytes `ABC`. No SQL statement, security sample, or external target was used.
- Corrected at: `1b465de5c4f5feb0b5ab2496c29cc49e5f785dbb` (PR #318).
- Fix: added public built-in name resolution and byte transformation and routed rule-level `t:sqlHexDecode` through the normal transformation pipeline.
- Regression evidence: `cargo test --locked -p modsec --test ordinary_transformations sql_hex_decode_runs_through_public_fruit_label_rule` checks the synthetic fruit-label rule match, unchanged plain control and empty value. `cargo test --locked -p modsec byte_conversion_transformations_cover_known_answers_and_invalid_hex` checks direct byte output/control/empty cases, exact and case-insensitive lookup, and unknown spelling. These establish only their asserted cases.
- Replay inventory note: the checked-in replay result predates this support and its unsupported row is historical adapter evidence. It must not be treated as a current engine result; the replay docs now identify this limitation and direct readers here.
- Remaining scope: independent review and merge-time verification; broader mapping edge behavior and a regenerated replay artifact are not claimed.
