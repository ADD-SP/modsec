# Verification gap: producer transcript compatibility and chronology

- Category: verification fault (converter contract)
- Status: fixed in this change; synthetic converter regression added
- Scope: `verification/crs_offline/producer_conversion.py` Rust producer transcript conversion
- Finding: converter accepted only the legacy five-field logging row despite the current bridge emitting an explicit audit channel and stored IDs. It also assembled phase rows by stage key, allowing disordered stage groups to appear complete after conversion.
- Impact: affected only direct `convert_rust` transcripts that used current six-field logging output or supplied stage groups out of chronological order. No engine behavior, fixture observation, or suite verdict is inferred to be affected; no prior suite results are claimed. Rerun the targeted benign synthetic converter KAT.
- Resolution: support current audit+ID and legacy ID-only shape explicitly; preserve audit decision or unknown; reject stage regressions, skipped stage ordinals, malformed channels, and incomplete stage lifecycle.
- Reproduction: `cd verification/crs_offline && python3 -m unittest test_producer_conversion.py`
- Evidence: deterministic hand-built fruit-label transcripts in `test_producer_conversion.py`; no original suites or live traffic used.
