# Ordinary query match context

For ordinary positive phase-1 bare `ARGS` query rules, singular `MATCHED_VAR` and
`MATCHED_VAR_NAME` macros in same-rule logdata use the final successful source-name
group candidate. Names are grouped case-insensitively by first query occurrence;
occurrences within each group retain their input order. Nonmatching fields still
establish group order. Adjacent ordinary TX assignments follow that order, and
later rules read the resulting state. Each transaction remains independent.

This correction preserves occurrence provenance and does not extend multi-hit
reason metadata. Keyed ARGS TX ordering and bare ARGS_GET name identity remain
separate known gaps. Chains, multiMatch, target updates, negation, body collections
and later-phase selection are outside this increment. See
`verification/ordinary-args-singular/README.md` for paired evidence and limits.
