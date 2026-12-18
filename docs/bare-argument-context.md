# Bare argument match context

Ordinary positive, single, unmodified `ARGS_GET` and `ARGS_POST` rules retain a
physical `ARGS_GET:key` or `ARGS_POST:key` match identity in each applicable phase.
Transforms change the matched value, not the field's original name. Case-insensitive
family spelling is reported with its canonical family.

Bare form values use first-seen ASCII-insensitive source-name groups, retaining
occurrence order within a group. An earlier field that misses the operator still
anchors its group. Singular message/data/tag context and ordinary TX action replay
use that projection, with capture snapshots paired with their source occurrence.

This slice excludes appended targets, unions, target updates, exclusions, chains,
multiMatch, negated selectors and generalized plural metadata. JSON/query selected
collisions and combined-ARGS TX replay remain separate known differences. It is
not a complete compatibility guarantee. See the T2804 evidence report and the
T2782 adjacent Gap list under `verification/`.
