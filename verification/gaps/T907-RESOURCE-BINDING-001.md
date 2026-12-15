# T907-RESOURCE-BINDING-001 — RESOURCE component versus native binding semantics

- **Category/status:** compatibility gap; open, partial component only.
- **Scope:** Native v3.0.17 `initcol:resource` binding and RESOURCE member access compared with the Rust `ResourceCollection` component. Current component has no SecLang/compiler/evaluator/transaction integration.
- **Discovery SHA:** `d8ffd1fd15e0569deb8bd5c327613525dec9eeac` (component revision before this evidence update).
- **Native evidence:** [`T907-resource-native-evidence/README.md`](T907-resource-native-evidence/README.md), exact local fixtures/client/command/output alongside it. The measured native implementation rejects explicit `initcol:resource=` at load (`unexpected Id`), whereas omitted binding is accepted and accesses persistent empty-key scope (missing reads empty, writes persist across transactions in that scope). These cases are not equivalent. Bound literal keys isolate scopes. Dot member-write spelling is measured to execute; colon spelling loads but leaves member absent.
- **Current Rust result:** component-level binding API is not wired to SecLang or transaction execution; no paired observable Rust behavior is claimed. Its rejection of an empty explicit key is an API contract, not proof of native behavior for omitted binding.
- **Repair/next step:** separate integration task must connect compiler/evaluator/transaction Resource handling to the persistent backend and preserve this binding distinction; create paired Rust/native permanent public regression tests before claiming compatibility.
- **Independent revalidation:** pending on updated PR head.
