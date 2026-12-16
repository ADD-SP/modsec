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
