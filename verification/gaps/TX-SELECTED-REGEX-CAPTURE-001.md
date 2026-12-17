# TX-SELECTED-REGEX-CAPTURE-001

- **Category:** semantic difference
- **Status:** repaired in the scoped ordinary positive regex path; author-side paired reproduction retained, awaiting independent review.
- **Discovered at:** integrated main `ecac5009a118101a43fc6f01354807890b057e60` (public PR #1009 comment `7792090979`; captured in `evidence/public-7792090979.md`).
- **Fixed at:** production checkpoint `1a17365f6b0ae3dbd7addd44681cc76705154344`; this PR carries the implementation plus regressions/evidence and later scope controls.
- **Scope:** ordinary positive regex over pattern-selected TX variables, with `capture`; capture data must reach matching-rule assignment RHS and subsequent consumers. No traversal/order change or selector-family broadening.
- **Minimal behavior:** seeded `TX.0/TX.1` are APRICOT; selected TX candidate is GUAVA. Native refreshes captures and phase-2 rule 208803 matches GUAVA; pre-fix Rust retains APRICOT and matches rule 208804. Literal-key control agrees.
- **Evidence:** `evidence/REPORT.md`, shared fixture files, source-built Rust/native clients, versions/commands/statuses, raw ordered stdout/stderr/OBS and comparison JSON under `evidence/{before,after,native-recheck}/`. Full retained source archive is SHA-256 `37cb3fc2fb426855b60f10b080792fcbbe1647daf470ebd1594bc680fffa9d4b` before extraction; fixture hashes are in `fixture-manifest.json`.
- **Result/limits:** paired author measurement: BEFORE 11/23 fixture comparisons equal; AFTER 22/23. Minimal capture is 9/9 post-fix. The public four-forward order mismatch remains (six differing rows) and is separately tracked by `TX-SELECTED-CANDIDATE-ORDER-METADATA-001`; do not infer its cause or claim it fixed. No independent review/verification claim; full scope and omissions in REPORT.md.
