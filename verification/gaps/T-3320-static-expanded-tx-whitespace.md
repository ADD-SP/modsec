# T-3320 — static TX destination whitespace

- **Category:** semantic difference
- **Status:** open; static validation intentionally unchanged by PR #1584.
- **Discovered on:** integrated main `168183b0` (reported by T-3320 closure).
- **Scope:** static `SecAction` TX destination containing whitespace; distinct from macro-expanded destination punctuation/control behavior in `T2856-REG-EXPANDED-TX-NAME`.

## Observation

Rule: `SecAction ... setvar:TX.fruit=pear tree`.

The T-3320 closure reports pristine native ModSecurity v3.0.17 accepts the rule while Rust returns `State(InvalidName)`. Evidence provenance: artifact `12d0df86-a3fa-4e11-ae90-eea9368b6aea` (T-3320 closure). This assignment records the observation from that report; it did not independently rerun the native probe. Current Rust path retains static destination validation, and the targeted dynamic-destination regression passes on PR #1584 head.

## Limits

No claim about whitespace quoting/forms beyond the reported rule, dynamic destinations, runtime value/readback, or broader static-name compatibility. Keep open pending independent reproduction and follow-up compatibility work; do not change static validation as part of #1584.
