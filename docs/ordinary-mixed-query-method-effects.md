# Ordinary named-query and request-method candidate effects

For an ordinary (non-chain, non-`multiMatch`) rule that combines a scalar `REQUEST_METHOD` selector with named `ARGS_GET:<key>` or `ARGS_POST:<key>` selectors, successful candidates are processed in the native selector order. Repeated values for each named argument retain their native reverse traversal order. Ordinary TX `setvar` effects are replayed for every successful candidate; the rule still retains one message, with metadata from the final ordered successful candidate. Capture values remain paired with their candidate. A later phase can read the final TX state.

This scoped behavior does not change chain or `multiMatch` semantics, scalar TX/ByMsg, NAMES, host overrides, parsing, or header handling. See `verification/gaps/ORDINARY-MIXED-QUERY-METHOD-EFFECTS-001.md` for the measured evidence and explicit limits. The evidence uses only finite synthetic fruit-label pass/log rules; it is not a general compatibility claim.
