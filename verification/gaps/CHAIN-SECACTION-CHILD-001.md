# CHAIN-SECACTION-CHILD-001: ordinary child attaches across independent SecActions

- Category: semantic difference (chain association and execution order)
- Status: fixed locally; independent verification pending
- Discovery: #885 integrated at `40053c237bb0751ea4a1d1b4020f764e2fd68432`; public evidence #7766736846 and Designer bundle `44a008de-b491-4ba5-bc46-ca451130fc6d`.
- Evidence: `verification/gaps/evidence/CHAIN-SECACTION-CHILD-001/REPORT.md` (immutable source-only native bundle; SHA-256 `39deff4413bdb06387822e39d1efffe411c000b4861855b11120bfa35e01109c`).

## Reproduction and scope

Designer measured unmodified local native v3.0.17 with same physical fixtures via public file/text APIs, fresh transactions, ordered host results, group/member readbacks, source lines, messages and TX reads. Commands, inputs, build/provenance, raw output, limitations and bilingual native report are retained in the evidence bundle. It includes exact #885 controls, named-argument child-after-actions case, a three-link chain, explicit child-ID/phase accepted controls and invalid pass/orphan rejections. The reconstructed public residual is explicitly not claimed to be the unavailable original fixture. See bundle report for full scope; evidence is participating, not independent.

Rust now preserves a pending ordinary-chain association across literal SecAction declarations. If a later nondisruptive ordinary rule continues that chain, compilation folds it into the chain at the starter's position and schedules independent SecActions immediately after the completed group, retaining action relative order and identity. Existing tail-only open-chain behavior remains a one-member group; unrelated intervening declarations and invalid disruptive children are not generalized into acceptance. A permanent regression asserts group extent/IDs, hit, child miss, starter miss, ordered TX effects, ordered observable messages and fresh transactions. Existing completed-chain, tail-only and rejection cases remain in `chained_rules`/`enrolled_chain_extent`.

## Verification lifecycle

Author targeted checks are recorded in PR. Rust has not yet been paired on the identical native physical fixture across before/after endpoints, and the native evidence is not independent verification; those are explicit remaining verification limits. Do not close until independent reproduction, clean build/test/lint/fmt checks, and second-stage §5.5 follow-up (if applicable) are complete. No FFI or unsafe code was introduced; no indirect §6.4 object change is identified.
