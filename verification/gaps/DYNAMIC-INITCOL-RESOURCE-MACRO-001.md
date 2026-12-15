# DYNAMIC-INITCOL-RESOURCE-MACRO-001 — computed RESOURCE binding

- **Category/status:** Native-observed behavior / Rust implementation gap; bounded native results recorded, implementation and paired regression pending.
- **Scope:** `initcol:resource` with ordinary TX value expansion, synthetic fruit labels only. Member actions/selectors are not implemented by this increment. No identity, sensitive values, external traffic, or production libmodsecurity are involved.
- **Issue provenance:** Public issue #533 (7742474297), source report at `5dd8896928c8aafca48c960a8d8486043d9b0d81`. The original issue artifact could not be retrieved. Consequently the report token `%{TX.key}` is a reconstruction, not an asserted byte-identical original fixture.
- **Native source/environment:** Unmodified installed ModSecurity v3.0.17, public C++ client and local configuration fixtures per designer agent-2371. The reported evidence artifact `e3e6168c-6457-4bac-b9bc-fa6b4c6fec8f` was unavailable for download in this turn; outcomes below are transcribed from that agent's message, not independently reproduced here.

## Native observations reported

Observable member labels came from native `m_data`/`m_match` labels (not inferred from load outcomes). Default and missing `TX.key` selected `RESOURCE:::::marker|pear-label`; missing was separately confirmed by `&TX:key=0`. A present empty TX value, constructed by `setvar:tx.key=%{TX.absent}`, was distinguished with `&TX:key=1` and `key=[]`; its key produced the empty-prefix label. TX `lime` produced `RESOURCE:lime::::marker`; prefix/suffix produced `RESOURCE:basket-plum-fruit::::marker`; a missing prefix yielded `RESOURCE:basket--fruit::::marker`; repeated macro expansion yielded `RESOURCE:lime-lime::::marker`.

For same-action ordering, prior `lime` followed by `initcol:%{TX.key},setvar:tx.key=plum` selected the effective `plum` label. A same-owner RESOURCE marker write occurred before the new binding: selector under lime was absent; rebinding with missing macro later exposed prior `RESOURCE:::::marker|pear-label`. SecRule match ownership and phase-2 separate-action write/selector were measured. Reuse-clean GET/POST/PATCH/GET selected lime only on POST, with no subsequent selector labels. A separate same-rule reuse case shows default namespace data can persist independently from transaction binding.

All accepted non-deny cases returned phase calls `1` with no intervention. Known-answer POST denied with 403. Literal-empty at EOF/one newline loaded (`LOAD=1`) but followed by subsequent rules failed (`LOAD=-1`); this does not establish general empty-literal acceptance. Direct empty-setvar spellings were rejected and are not evidence for empty values.

## Boundaries and implementation follow-up

The Rust evaluator currently represents `InitResource` as a literal `String`, rejects macro-containing keys at compile time, and queues binding after rule actions. This record does not claim Rust parity, final-EOF loader semantics, selector/action integration, or comprehensive native behavior. Implement bounded `%{TX.name}` key expansion at the existing action execution point, retain literal behavior and other collection semantics, expose readback, and add public regression cases before considering closure. Keep the reconstructed-vs-original distinction in all reports.
