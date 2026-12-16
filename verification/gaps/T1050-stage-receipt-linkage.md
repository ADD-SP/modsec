# T1050 — preserve stage identity through receipt conversion and pairing

- **Category/status:** verification-tool chronology and attribution defect; scoped synthetic controls added in PR #913 (not an engine finding).
- **Evidence:** commits `88ee26f8` and `cd9e7b17`; `verification/crs_offline/test_producer_conversion.py::test_current_native_conversion_then_pair_report_preserves_stage_labels_and_receipt_mismatch`.
- **Finding:** stage-indexed records can only support an assertion when producer construction, ordered phase/boundary records, retained channel labels, and the observed startup facts remain attributable to that same stage and transaction. A separately supplied effective-load receipt is not an observation. If its startup facts contradict measured facts, comparison and assertion are unavailable.
- **Scope/impact:** historic outputs from this adapter that relied on reordered, duplicated, shifted, or receipt-only stage associations must be treated as unverified for the affected stage; no historic run was re-executed or reclassified here. This record does not claim that such a specific historic result exists.
- **Evidence boundary:** deterministic ordinary synthetic fruit-label KATs through the converter and paired report only. No producer, engine, scenario corpus, network, or original suite was run. Older shapes remain limited to the fields they actually emit; they do not establish startup provenance.
- **Reproduction:** `cd verification/crs_offline && python3 -m unittest test_producer_conversion test_paired_report`.
