# Ordinary combined argument match context

For a positive, unmodified, single bare `ARGS` target, successful argument
contexts use first-seen ASCII-case-insensitive source-name groups. Query members
precede form members when establishing the groups; occurrences within a group
retain their source order. Even an earlier member that does not match establishes
its group's position. Physical key spelling is preserved after canonical `ARGS:`.

Ordinary TX assignments replay candidate-major in that order. Singular match
metadata, message/data/tag expansion and regex captures select the corresponding
final successful context, including when there are no TX assignments. Physical
match vectors are not reordered or deduplicated.

This does not define new behavior for chains, unions, negation, exclusions,
startup/runtime target changes, multiMatch or custom variable overrides. JSON/XML
parsing and general plural metadata semantics are unchanged. Evidence and remaining
Gaps: [T2826 report](../verification/evidence/T2826-combined-args/REPORT.md).
