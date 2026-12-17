# T-2151 exact integrated 480 AFTER

Participating-author Designer measurements only, NOT independent verification, review, acceptance or Safety evidence. Concrete author request: exact 480ae27f10b80366090fa0a1bf419d3a8d0347b0. Task fork verified through get_task.workspace.base: d0797e29701d72374e6b1fddef128191574164eb.

## Provenance and execution

Previous original BEFORE/reference and e62 AFTER restored from immutable source-only artifact 0ec8c818-5c2f-4c5d-82f7-d2f7c1f8dd99 (SHA256 6a43b02e6f01a79cb43410d12d90c2e4fba565366c1f24be883bab07817b41f1) to /tmp/t2151-restored. Historical original runtime reference was installed unmodified v3.0.17; endpoint and build provenance retained in REPORT.md and historical records, not relabeled as a new native run. Native and BEFORE NOT rerun. Earlier temporary physical files did not survive reset; this uses checksum-identical restored bytes, no original-inode continuity claim.

Actual commands this turn:

```
git clone --shared --no-checkout /workspace /tmp/t2151-after480-source
git -C /tmp/t2151-after480-source checkout --detach 480ae27f10b80366090fa0a1bf419d3a8d0347b0
git -C /tmp/t2151-after480-source rev-parse HEAD
git -C /tmp/t2151-after480-source status --porcelain
cd /tmp/t2151-restored
sha256sum -c inputs.sha256
python3 reproduce.py --source /tmp/t2151-after480-source --label after480
python3 normalize.py
python3 compare_480.py
sha256sum -c inputs.sha256
git -C /tmp/t2151-after480-source status --porcelain
```

Exact source SHA printed and clean status before/after; product /workspace untouched and clean. Frozen inputs checksum verification passed before/after. Added only after480 normalization label and comparison script. Allowlisted versions/build flags only in records/environment-after480-allowlist.txt. Build command and endpoint recorded in records/endpoint-after480.txt; external client `cargo build --offline --locked` PASS (debug, 21.97s). All 28 fixed benign fruit file executions returned zero; printed rejections also exit zero, so this is not 28 compatibility passes. C++ reference public processURI(uri,method,version), tx.m_rulesMessages; Rust public tx.messages(). No instrumentation, interventions, traffic or product changes.

## Observed results versus assertions

196 historical/current records normalized; 15 historical BEFORE/control assertions passed. 10 exact-480 evidence assertions passed, including all eight bounded core controls (excluding core-unbound) matching v3.0.17 across all three ordered transactions. Observable full-file equality: BEFORE 3/28; exact 480 AFTER 10/28. All 28 exact-480 normalized observations equal prior measured e62; not inferred from code. Ordered raw stdout/stderr saved separately as records/after480-*.txt and .stderr. Separate comparison table records/comparison-480.tsv, assertions records/assertions-480.json, combined records/normalized.json.

Remaining bare RESOURCE/RESOURCE.KEY and unbound-write limitations persist; grammar-equals load acceptance matches but execution differs. No general compatibility claim, body/response or audit-sink coverage. Normalization retains order, transaction identity and semantic messages/data; successful stage representations normalized, load error wording excluded from equality only. Historical REPORT.md explains originals and limitations.

Product build/tests/Clippy/formatting NOT performed by me; author owns those separate checks. The external client build is not a product acceptance build. This run directly measures the requested integrated endpoint and reuses unchanged reference observations without duplicating measurements for packaging.

## Reproduction

Extract source-only archive; supply clean exact SHA checkout, then run the commands above with local paths. Same saved clients/rules/transactions, no regeneration. Optional --reference rebuilds saved C++ source using pkg-config modsecurity and opens the same physical files; not needed for this preserved comparison. Archive excludes executable binaries, targets, source checkout, build directories and caches. Sources, exact inputs, raw/normalized records, historical and current reports and reproduction scripts are included.
