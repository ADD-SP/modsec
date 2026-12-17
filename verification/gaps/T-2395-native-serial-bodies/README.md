# T-2395 Native Serial selected bodies

- Category: semantic difference (framing); status: open pending a paired rerun at the corrected head.
- Scope: ordinary in-memory Native Serial, selected request/response body parts C/E, fixed synthetic fruit bodies only.
- Observed at: `88d23a5134215f288b9c9aa248f8bad2f9872be7` (pre-correction checkpoint).
- Expected/actual: participating Designer source-built comparison found 4/12 normalized complete records equal and ordered messages equal 12/12. Eight nonempty selected-body records differed: the pre-correction Rust endpoint included an extra LF before C/E boundaries relative to native; the retained `after/framing-observations.txt` records exact bytes. Scope and caveats are in the paired report.
- Reproduction inputs, source clients, scripts, raw outputs, and report: [`../../evidence/t2395-author-paired/source-only-paired-results.tar.gz`](../../evidence/t2395-author-paired/source-only-paired-results.tar.gz). SHA-256: `7694c8f14b2419068dca15c59121d899d3bd4ee41f93559dd41e24e7dabc5d9b`.
- This is author evidence from a participating Designer, not independent review or closure. A subsequent checkpoint changed the body framing; no paired result at the current head is claimed. Root cause and applicability of the correction remain unconfirmed by pairing.
