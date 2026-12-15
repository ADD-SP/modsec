# RULE-ID-WIDTH-001: full-width decimal rule identity

**Status:** implementation and author regressions complete; independent review and verification pending. **Category:** semantic difference. **Scope:** rule-ID loading and identity projections in the Rust public API and compiled rules.

## Original report and evidence

The motivating observation is the synthetic ordinary rule with ID `7730636769`, compared with ordinary ID `52004` and other boundary controls. The unchanged v3.0.17 public C++ API retained the exact decimal ID in the native rule/message identity and accepted the large ordinary rule. Native `RULE:id` readback returned the full decimal string. Designer's 139-case measurement bundle, raw output, environment, generator and executable harness are preserved at `T860-native-evidence/observations.tar.gz`; its report is copied alongside it. Reproduce in the reference image:

```sh
cd /tmp
tar -xzf /path/to/repository/verification/gaps/T860-native-evidence/observations.tar.gz
cd /tmp/native-id
bash run.sh
```

The measurement harness was rerun for this task: **139 fixture outcomes retained; measured invariants passed**. It is supporting designer evidence, not independent verification, and is not a claim of exhaustive compatibility.

## Implementation and regression

The Rust implementation now uses public `modsec::RuleId = u64` for parsed rule IDs and full identity through duplicate checks, continuation metadata, update metadata selectors, compiled rules, rule origins, action/extension contexts, outcomes, events and retained messages. Overflow, zero, missing, signed and non-decimal values remain rejected. It does not narrow values to produce identity.

`crates/modsec/tests/phase1.rs::rule_ids_above_u32_are_preserved_across_compile_and_observation` permanently captures the original synthetic large-ID load, outcome, retained message, no false duplicate against ID `52004`, true full-ID duplicate detection, and selector-specific removal rejection. `rule_id_width_boundaries_keep_full_identity_and_reject_overflow` covers ordinary positive values, both sides of signed/unsigned 32-bit boundaries, the reported large ID, `u64::MAX`, update-by-ID and malformed/overflow controls. Reproduce with:

```sh
cargo test -p modsec --test phase1 rule_id --locked
cargo test --workspace --locked
```

## Selector projection and remaining scope

Full rule identity does **not** mean all selector operands have full width. Native measurements distinguish static `SecRuleRemoveById` and runtime `ctl:ruleRemoveById` (nonnegative signed 32-bit operand projection) from full-ID rule identity. The Rust implementation retains a separate checked selector parser and compares its projection without truncating the full ID. The checked-in regression exercises the upper accepted boundary and rejects the next value. `SecRuleUpdateActionById` is exercised against full IDs across the tested integer boundaries; `SecRuleUpdateTargetById`'s full-ID native measurements are retained, but this PR does not broaden or claim exhaustive validation of that selector or every update interaction.

Remaining unverified semantics include arbitrary u64 boundary combinations against native (the largest Rust-only ID is covered as a storage/load safety boundary, not asserted native-compatible), chain-specific behavior, complete range-selector interactions, and broader update/action interactions. The existing original `RULE:id` selector-specific behavior remains separate from the identity-width migration. No Gap closure is claimed.
