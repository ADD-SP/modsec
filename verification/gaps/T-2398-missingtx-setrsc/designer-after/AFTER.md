# T-2398 combined paired result

Participating designer/author evidence by agent-5677, **not independent**.

| Measurement | Rust endpoint | Runtime-empty configs with equal paired results | Total equal configs |
|---|---|---:|---:|
| BEFORE | de516a4165b55c4f19f0bf729af8c266124c3e75 (actual task workspace.base) | 0/8 (56 phase1 errors) | 8/17 |
| AFTER | 78a178e48b792f10e9f49877d05474a25cf105cd (author's requested production checkpoint) | 8/8 (56 complete transactions) | 16/17 |

The author supplied source-only Git bundle fa899020-8d48-4532-a073-95a8ff2ae2ab, SHA25665cc39e21d870e35cea8d45e34a4bd172d6a8d95793eeb3b7f2ede7a1cf600a8. Driver granted same-team read access after an initial unavailable-artifact error. Bundle hash and prerequisites verified before fetch; Git checkout resolved the exact measured SHA. The bundle's test-only HEAD4a00bc06e257ca9eaf64766e4a929343b85a2474 is NOT the measured endpoint; direct restricted comparison verified no production-src difference from measured78a to4a. Later author commits are not measured or claimed covered. Source access failures produced no reliable AFTER execution and are not counted.

Both clients were recompiled from retained source in the second disposable checkout, without product edits, native source edits or instrumentation. Final source build success logs for BOTH endpoints are retained separately. No designer Rust-test/Clippy/fmt run is claimed. Cargo.lock bytes unchanged. Installed/runtime pkg-config native3.0.17 remains the same unmodified supplied library (identity details in REPORT.md/versions.txt/reference-link.txt).

## Actual result, not an inferred assertion

The SAME preserved physical config/input files were read sequentially for both engines BEFORE and AFTER. Hash/device/inode receipts compare exactly across all four runs; `continuity.txt` records checks. Native raw stdout is byte-identical BEFORE/AFTER (stderr nondeterministic warning IDs/times remain raw). No historical inode continuity is claimed. Both pairs' normalized records and assertions are retained, not overwritten.

AFTER: 14 configurations load on both engines, 98 transactions /490 phase successes per engine, **675/675 ordered public messages exactly equal**. Quoted-empty and bare-action reject controls also agree, giving16/17 config-level equality. All eight runtime-empty configurations now match public native output, including the explicitly reconstructed #1137 residual and the positive, absent-member, computed-empty, bound-before/after-write, separate empty record, previous-name reselection, alternate unrelated label, TX readback and next-GET controls described in REPORT.md. The original exact public fenced case control remains equal.

Examples observed AFTER on both engines:
- reconstructed POST937303 `RESOURCE:::::rind|medlar|medlar`; phase2 937304 `medlar`; subsequent GET retains medlar.
- `bound-after-only` preserves medlar under named quinceCrate but reads empty after selection of computed-empty; later named preselection still sees medlar.
- `empty-reselect` preserves salak in the empty-selection record separately from named medlar and restores `RESOURCE:quinceCrate::::rind|medlar|medlar|medlar` on reselection.
- Rust-only HOST observations show computed-empty `resource_collection_key()==Some("")`; returning to quinceCrate shows Some("quinceCrate"). These are NOT paired to an unmeasured native exact-key getter, nor a claim that explicit host API input "" should be accepted.

Remaining separately disclosed adjacent syntax mismatch: unquoted `setrsc:` accepts native and rejects Rust. Native-only seven transactions/35 phase successes carry zero public messages under that minimal config. Thus total native AFTER count is105 transactions/525 successful phase returns vs Rust98/490. **675 equal messages do not erase the load mismatch.** The original quoted `setrsc:''` and bare `setrsc` reject controls still agree. No prior regression was weakened or modified by this designer.

53/53 observation/control assertions satisfy at each endpoint. These explicitly check expected BEFORE errors/AFTER equality and the remaining mismatch; assertion satisfaction is separate from behavior compatibility. No universal compatibility claim.

## Reproduce

Preserve extracted shared `evidence/` files. In two disposable source checkouts, verify the exact endpoints before invoking the same source script:

```
git -C BEFORE rev-parse HEAD  # must be de516a4165b55c4f19f0bf729af8c266124c3e75
bash evidence/reproduce.sh BEFORE /tmp/repro-t2398-before
python3 evidence/compare.py /tmp/repro-t2398-before
python3 evidence/assertions.py /tmp/repro-t2398-before before

git -C AFTER rev-parse HEAD  # must be 78a178e48b792f10e9f49877d05474a25cf105cd
bash evidence/reproduce.sh AFTER /tmp/repro-t2398-after
python3 evidence/compare.py /tmp/repro-t2398-after
python3 evidence/assertions.py /tmp/repro-t2398-after after
```

Only source files, inputs, reproducible commands, output records and allowlisted version/build information are included. No binaries, target cache, Git database or full environment. See REPORT.md for exact public provenance/unspecified historical bytes, failed input-development exclusions, normalization, native phase4 no-message limitation and other untested scope. The prior BEFORE archive9c872fe7-e504-49f3-843d-952d565850f8 remains valid; this combined archive adds AFTER and continuity receipts without repeating completed baseline measurements for packaging.
