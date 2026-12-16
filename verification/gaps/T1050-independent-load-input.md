# T1050: independent load declarations for paired stage linkage

- Category/status: verification tooling; scoped implementation, FAST.
- Scope: `verification/crs_offline/paired_report.py` consumer and its synthetic producer-conversion KAT.
- Finding: the reporter's previous declaration lookup came from the inventory stage, which conflated expected metadata and independently declared load facts.
- Change: optional separate `load_declarations` input keyed by complete source path, digest, case ordinal and stage ordinal. Zero or multiple matches yields unavailable load evidence; no values are synthesized. Existing callers remain compatible.
- Evidence: `python -m unittest discover -s verification/crs_offline -p 'test_producer_conversion.py'` (8 tests passed); synthetic repeated fruit labels only. New positive and missing/duplicate-position mutation controls traverse transcript converters and paired consumer.
- Limitation: linkage is not authenticity; no real inventory, suite, producer, engine, scenario or instrumentation was used. Not suite credit.
