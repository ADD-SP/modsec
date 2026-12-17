# Public counterexample crosswalk

This note compares the complete fenced `minimal-unbound.conf` reduction in public PR #1047 comment #7799398236 with the published fixture and recorded client input. It does not claim access to, or physical continuity with, the original historical fixture.

## Source and byte identity

The comment was retrieved with `read_discussion(pr=1047)` and its full `item.body` saved as `public-comment.txt`. The `New reduction (shared `minimal-unbound.conf`):` Apache fence was extracted from that body, including the final newline immediately before the closing fence. Its bytes are identical to `cases/minimal-unbound.conf`: 495 bytes, SHA-256 `51ceaf1e05ffb70444d76e8e5723b315fc7ec41904cf122d338f3153f6c8b1cb`. Thus all six rules, IDs 963001–963006, and their order match exactly. Fence delimiters and Markdown framing are not rule-file bytes.

The public transaction-0 request is `GET /orchard/fig?q=apricot&q=papaya`. The matching row is `inputs.tsv` (`minimal-unbound`, transaction 0); the harness uses that same fixture and input file for its Rust and native clients. This verifies the public transaction-0 method and URI. The comment reports repetition across fresh transactions; the retained input matrix records transactions 0–2 with that same request. The comment does not enumerate a separate set of public transaction-1/2 facts, so those are documented as the harness's repeated cases, not silently attributed to the public report.

## Ordered observations and reproduction limits

Public report #7799398236 records the relevant ordered observations: both clients log rule 963002 with `fig` and rule 963003; native additionally logs 963004 in phase 1 and 963006 in phase 2; rule 963005 does not log on either. It reports phase completion on both and a separately agreeing bound control. The original raw dataset for that public integrated-main run is not present here; those facts are cited as the public report, not represented as locally re-executed historical observations.

The retained paired records are the participating Designer's later source-built run, not an independent replay. `REPORT-AFTER-67b8250.md` records Rust endpoint `67b82504dc07d26ff9a3397bbd92c9ce37a6ecca`, reuse of original v3.0.17 native records, and the physical continuity limitation. For the exact public fixture, `comparison-after-67b8250.json` shows ordered equality: 91 native and 91 Rust normalized rows, no rows unique to either side. Raw provenance is `raw/native-before.tsv` (native v3.0.17) and `raw/rust-after-67b8250.tsv` (Rust exact endpoint); versions and source-build command are in `versions-after-67b8250.txt` and the report. Reproduce the archived normalization/assertions with:

```sh
python3 verification/gaps/evidence/T-2239/assertions.py after-67b8250
```

The harness recreation command and source-build commands are in `run.sh` and `REPORT-AFTER-67b8250.md`; run from its documented `/tmp/t2239` source-only archive layout. This is finite ordinary synthetic fruit-label evidence only. It is not independent verification, a replay using the original physical historical files, proof about unreported historical conditions, or broad compatibility evidence. Separate computed-empty and missing-TX observations remain unequal and outside this fix.
