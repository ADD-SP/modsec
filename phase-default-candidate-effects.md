# Phase defaults and candidate-local assignments

Phase-default `setvar` actions are committed once after a rule's full match.
Declared and action-update assignments still visit each successful candidate.
The engine retains the default-action segment in the compiled rule, so adjacent
assignments with identical bytes do not erase that distinction. The fallback
collection dispatcher follows the same boundary. MultiMatch default assignment
commit occurs on the final successful round, independently of round metadata.

The original selected `ARGS:notice` case-collision composition now yields
`TX.steps=3/4/3` for GET/POST/GET and POST redirect logdata ending `steps=4`, as
measured with pristine v3.0.17. Request state, capture association, logging and
retained redirect metadata are checked separately. No input/ID-specific behavior,
new dependency, unsafe code or API is introduced.

This is not complete compatibility. MultiMatch selected-collision ordering and
capture/message association remain different in a measured control. The five
pre-existing #1415 collision-order residuals are not closed. Audit text after
early intervention and missing response-section facts retain their existing
limits. No official/CRS, random-count, full audit, persistence, coverage-threshold
or acceptance claim. Rapid iteration; §2.2 is not met. See
`verification/phase-default-candidate-effects/REPORT.md` and
`verification/gaps/PHASE-DEFAULT-CANDIDATE-REPLAY-001.json`.
