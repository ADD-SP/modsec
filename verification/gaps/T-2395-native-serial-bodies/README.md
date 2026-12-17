# T-2395 Native Serial selected bodies

- Category: semantic difference; status: open (framing plus a separately observed processed-prefix discrepancy).
- Scope: ordinary in-memory Native Serial, selected request/response body parts C/E, fixed synthetic fruit bodies only.
- Observed at: `88d23a5134215f288b9c9aa248f8bad2f9872be7` (pre-correction checkpoint).
- Expected/actual: participating Designer source-built comparison at `81c5a1f3d9b2b64beba01848a30b0a707154d3f0` found 4/12 complete records equal and ordered messages equal 12/12. Seven records differ only by one missing LF before Z. The eighth, `partial-0`, also differs in payload: native C=`apple`, E=`mango` (5-byte ProcessPartial), Rust C=`apple pear`, E=`mango plum`. Earlier extra LF before C/E was corrected. Exact observations and limitations are in `corrected-81c5a1f/CURRENT-REPORT.md` and its archived raw records.
- Reproduction inputs, source clients, scripts, raw outputs, and report: [`../../evidence/t2395-author-paired/source-only-paired-results.tar.gz`](../../evidence/t2395-author-paired/source-only-paired-results.tar.gz). SHA-256: `7694c8f14b2419068dca15c59121d899d3bd4ee41f93559dd41e24e7dabc5d9b`.
- Corrected-head archive: [`../../evidence/t2395-author-paired/corrected-81c5a1f/`](../../evidence/t2395-author-paired/corrected-81c5a1f/), source artifact SHA-256 `91f48a95b1784979766838a5dd069d24a2b63e20a896b90bafa7557a5b11434b`. Author evidence from a participating Designer, not independent review or closure. Assertion fails; findings remain open. No broad compatibility claim.
