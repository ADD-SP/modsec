# CTL-TOKEN-ADMISSION-001 — ordinary target-control field admission

- Category: semantic difference / missing functionality.
- Status: open; tag portion fixed by participating implementation, independent
  integrated verification pending; ID portion depends on public #1350.
- Discovered baseline: `805fc99e3aa21e535d4261e0041a30a066767040`.
- Fixed tag production/test revision: `702f123602682ac2acfd206c50f8f1c4950405ef`.
- Task: T-2825. Related public PR: #1350 (selector filtering, not this root).
- Evidence and commands: [report](../ctl-token-admission/README.md), source,
  original local inputs and raw before/after results archived beside it.

## Original and minimized counterexamples

`ctl:ruleRemoveTargetByTag=fruit;REQUEST_METHOD;unused` in a normal SecAction
or matching SecRule: native v3.0.17 accepts and suppresses the subsequent literal
fruit-tagged REQUEST_METHOD action; baseline Rust rejects. Original files:
`cases/tag-extra-field-action.conf`, `cases/tag-extra-field-rule.conf` under
`verification/ctl-token-admission/`. Minimal reproducer retains SecRuleEngine On,
the controlling action and one tagged REQUEST_METHOD rule. Removing the third
field makes baseline Rust load, preserving a distinguishing ordinary control.
Empty first/interior target fields are additional accepted forms; a missing
second field remains rejected. Root: Rust validated each field as nonempty and
rejected extra separators rather than validating the scanner token and consuming
native's first two getline fields. All original and minimized token forms are
permanent in `phase1::ctl_token_admission`, including subsequent TX effects.

ID ordinary/leading-zero/numeric-prefix/extra-field/interior-empty cases are
retained separately in the same case directory and evidence archive. Native
accepts 10 of 14 ID files; baseline/fixed Rust reject those 10 because ordinary
ID target-control support is not yet on this baseline. Do not count this
implementation as correcting ID admission or filtering. After #1350 merges,
reassess its residual helper semantics without duplicating runtime filtering.

## Limits and closure

Only ordinary literal scalar targets, local GET/POST transactions, phase 1,
load status, no intervention, ordered retained message IDs and downstream TX
write/read effects were compared. Native error text and raw callback warnings
are retained, not treated as exact-string requirements. No full audit/capture/
collection comparison, random verification, independent conclusion or closure.
The tag fix and all associated forms require independent integrated verification;
remaining ID scope stays open. No self-closure.
