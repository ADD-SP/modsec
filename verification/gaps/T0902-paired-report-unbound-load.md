# T0902: Paired report admitted observations without load receipts

- Category: verification tool defect
- Status: fixed in PR #902 follow-up; producer-conversion integration remains unavailable pending its owner
- Scope: `verification/crs_offline/paired_report.py` readiness and load association
- Confirmed at: `5796a77d61cd526b33d7117edb41de216aba6486`
- Finding: binding status `unavailable` did not prevent the readiness predicate from yielding `complete`. Thus legacy rows lacking an inventory identity/transaction receipt could expose IDs and be compared.
- Impact: paired-report results from any stage lacking explicit producer load identity and transaction association were not full evidence. This does not invalidate observations with a valid exact association, assertion dispositions independent of loading, producer outputs, or unrelated verification tools. Existing producer-conversion end-to-end checks currently emit no association and must therefore be treated as unavailable; converter changes are out of scope and belong to its owner.
- Fix: only `valid` binding can satisfy readiness. Missing evidence is `load_evidence_unavailable`; mismatches remain distinct. Synthetic pairing controls supply explicit receipts. A dedicated negative KAT proves missing evidence cannot produce IDs or comparison.
- Reproduction: `python3 -m unittest discover -s verification/crs_offline -p 'test_paired_report.py' -q`
- Scope limitation: hand-built synthetic fruit labels only; no corpus, engine parity, or suite execution is claimed.
