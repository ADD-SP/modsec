# T1739-ORIGIN-LINE-001: composed rule origin lines

## Status

Regression coverage and implementation are present on the task branch; paired
native evidence is required to characterize exact compatibility. This record
tracks the public behavior where a rule message exposes its source context.

## Reproducer and observed scope

The triggering case composes independent default-action units before a rule
unit. A message generated from the rule must retain the physical source line
within its own unit, rather than the line in the synthetic concatenation.
The known differential is native/legacy rule source at line 2 versus composed
stream line 3. Similar cases include repeated origin labels and separately
joined streams; the public expected result is rule-attributed source context.

The permanent Rust regressions cover ordered defaults, repeated labels and
source mappings while retaining the existing loader, host projection and
execution assertions. The intended implementation uses source identity/maps,
not filename, test-input, or fixed-offset special cases. Error behavior and
unsupported syntax remain governed by the existing typed loader errors.

## Evidence ledger

| Field | Value |
|---|---|
| Discovery | T1739-ORIGIN-LINE-001; public review evidence #6368710503 on `dfacc32e2b0af527cafeffe9034b1b0fb4b475dc` |
| Task | T-1745; PR #891 |
| Permanent regression | Rust integration tests in the task branch (normal composition, order, repeated origins, legacy control, and execution) |
| Paired raw source/results | Participant artifact `85a463e9-1139-459d-b56c-57644e1e1997` (SHA-256 `5a1ac60d58d89d185de768df3994645f95be446279f51d3c4362f038d3fb3905`); pending transcription into checked-in evidence files |
| Limitation | Do not infer whole-engine compatibility from this narrow message-context behavior. |

Before closure, attach the artifact's source identities, physical input,
configuration, exact native/Rust commands and raw ordered outputs, with separate
locked build directories and checksums. Preserve any unresolved native variant
as open rather than inferring success from tests alone.

## Paired evidence (participating Designer, not independent)

The source-only participant bundle is preserved and expanded under
[`T-1745-paired-evidence/`](T-1745-paired-evidence/): exact physical synthetic
fixtures and SHA-256 hashes, participant sources and command index, unmodified
native v3.0.17 source/client/raw results, before/after public Rust raw stdout
and stderr, build outputs, normalized outcomes, and reproduction instructions.
The archive itself was verified as SHA-256
`5a1ac60d58d89d185de768df3994645f95be446279f51d3c4362f038d3fb3905` before
extraction. No archived executable was run.

The participant report records 144 Rust process executions (72 per revision;
12 configurations × two origin modes × three loader routes), using the same
physical files and ordered synthetic transactions. Native outputs are retained
from the participant's measured run, not rerun here. The observed primary
minimal case has native line 2, pre-fix composed line 3, and corrected
composed line 2. The correction also aligns the listed joined, repeated-label,
early/late, comments/blanks, CRLF, and no-trailing-newline cases. Rule/message
data and event order are preserved. The continued-rule case remains an explicit
unsupported composed/legacy subset (native accepts); general stream accepts it.
Other multiple-default route differences and duplicate rejection are retained
in the detailed table and raw results, rather than being hidden by this focused
line-context result. See `REPORT.md` and `SUMMARY.md` in the evidence directory
for measurement scope, exact limitations, and participant provenance.

### Reproduction on this task head

I reran the paired public Rust harness using these same physical fixtures and
participant native raw results, with separate locked target directories and
`RUSTFLAGS='-D warnings'`, comparing baseline
`40053c237bb0751ea4a1d1b4020f764e2fd68432` to task head
`c4b81d3a1847c316d39fc2dd1ed656ea68a5bacc`. The exact script, command index,
raw outputs, build logs, and normalized output are under
`T-1745-paired-evidence/current-head/`. To replay, stage the evidence tree
with its native fixture subdirectory in the archive layout expected by the
runner (`evidence/` and sibling `t1745-native/`), then run the checked-in
`current-head/reproduce.sh` script (which pins the exact task-head SHA) from
that staging root against a local repository containing the two commits.

Result: both locked builds passed; all 144 client runs exited 0; normalized
results exactly match the participant's after-fix matrix. This reuses (does not
claim to independently reproduce) the archived native v3.0.17 observations.
It is participating author evidence, not independent verification; it covers
only the specified public message/retained context and synthetic inputs, not
full §5.3 behavior, arbitrary transforms, all syntax, later phases, concurrency,
or unsafe behavior. The current-head rerun's raw records are separated from the
participant's original outputs.
