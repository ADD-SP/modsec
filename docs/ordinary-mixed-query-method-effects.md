# Ordinary named-query and request-method candidate effects

For an ordinary (non-chain, non-`multiMatch`) rule that combines a scalar `REQUEST_METHOD` selector with one or more named `ARGS_GET:<key>` and/or `ARGS_POST:<key>` selectors, successful candidates are processed in the native selector order. Repeated values for each named argument retain their native reverse traversal order. Mixed successful and missing keys preserve candidate order; an absent selector contributes no candidate. Ordinary TX `setvar` effects are replayed for every successful candidate; the rule still retains one message, with metadata from the final ordered successful candidate. Capture values remain paired with their candidate. A later phase can read the final TX state.

This scoped behavior does not change chain or `multiMatch` semantics, scalar TX/ByMsg, NAMES, host overrides, parsing, or header handling. See `verification/gaps/ORDINARY-MIXED-QUERY-METHOD-EFFECTS-001.md` and its linked retained evidence for the public multiple-GET-key and POST+method examples, measured results and explicit limits. The evidence uses only finite synthetic fruit-label pass/log rules; it is not a general compatibility claim.

## Composition with the shared evaluator scheduler

The mainline chain-starter `multiMatch` commit/resume scheduler and whole-rule
success rounds remain separate from ordinary replay. Ordinary mixed selectors
replay only contiguous TX assignment blocks; they do not trigger whole-rule
rounds. Their final capture and retained message context are selected separately.
The shared `chained_rules` tests compose both schedulers in one transaction,
including a later chain gate miss and phase-2 readback. An inherited open gap for
interior chain-member `multiMatch` remains explicitly ignored and is not claimed
as supported. See the gap directory's `COMPOSITION-73D216D.md` for endpoint and
validation scope.
