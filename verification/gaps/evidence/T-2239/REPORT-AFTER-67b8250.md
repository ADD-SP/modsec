# T-2239 exact-checkpoint paired author evidence

Participating Designer agent-5297; NOT independent verification.

## Endpoints and continuity

Original measured Rust BEFORE is actual task workspace.base `7d86a62ff85ae688d389ff7f2fa8720cda1e6959`. New measured Rust AFTER is exact requested checkpoint `67b82504dc07d26ff9a3397bbd92c9ce37a6ecca`, clean detached local disposable clone. Original unmodified installed native v3.0.17 records reused, not remeasured. Intermediate Rust measurement `75bd9a0ce81400e05d757e91a11da3ff08899e5b` remains included.

Physical continuity limitation persists: `/tmp/t2239` was absent again at turn start. Restored source-only combined artifact `fd16851e-4487-4d7d-b494-3ac28ade531a` (sha256 4b01e35317efc50df4c4555a410994f6c8726680ff4705f6c4c90bf2d1d105e4). All original seven rule files and inputs.tsv verified against original inputs.sha256 BEFORE and AFTER execution. Identical bytes, not identical surviving physical inodes across turns. No input, client, assertion or normalizer source regenerated or modified. Within original paired measurements both interfaces consumed same physical files. Current AFTER consumes restored byte-identical files; original native records are retained. No duplicate native/BEFORE measurements for packaging.

## Actual findings

All seven configurations load. Rust ran 37 ordered transactions; original native records cover identical inputs/order. Complete normalized ordered equality now holds for all five in-scope literal-member configurations: exact public minimal-unbound (91/91 rows), bound control (106/106), altered labels (91/91), sequence (445/445), selection (446/446). No missing/extra rows in those configurations. The residual extra absent-member negation MSG 974010 from the previous checkpoint is gone, while present-empty and later/retained/changed/bound isolation witnesses continue to match.

Separately scoped computed-empty control remains unequal (111 native/106 Rust rows, 19 native-only and14 Rust-only rows); the new absent-member behavior removes five repeated cumulative negation snapshots versus intermediate Rust111 rows, without fixing its selected read discrepancy. Missing-TX control remains unequal (111 native/77 Rust,39 native-only and5 Rust-only rows), including Rust MissingVariable/PreviousExecutionFailed returns. These controls are not counted as agreement and are not merged into the literal-member cause.

Whole-config ordered equality: BEFORE1/7 -> intermediate3/7 -> current5/7. Native-derived assertions: native14/14; Rust BEFORE5/14 -> intermediate11/14 -> current12/14. Only two separate control assertions fail now: computed-empty selected read plum; missing-TX selected read plum. Assertions and behavior equality are separate measures; cumulative MSG snapshots are not distinct executions.

## Reproduction and checks

Unpack at `/tmp/t2239`, create disposable product checkout `/tmp/t2239/base` and detach exact SHA above. Do not run generate.py. Then:

```sh
(cd /tmp/t2239 && sha256sum --check inputs.sha256)
bash /tmp/t2239/run.sh after-67b8250
python3 /tmp/t2239/assertions.py after-67b8250
```

`run.sh` recompiles source clients with `c++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)` and `cargo build --locked --manifest-path /tmp/t2239/client/Cargo.toml`; only Rust runs on AFTER labels. Both source builds passed separately, Rust debug/default features, locked dependency graph. Harness execution and all input hash checks passed. Exact compiler/native versions and only allowlisted configuration are recorded in versions-after-67b8250.txt. No product tests, Clippy, formatting, coverage, Safety or workspace run performed or claimed. Product untouched, no commits.

Raw new observations: raw/rust-after-67b8250.tsv and stderr. Original native-before and Rust-before records remain included. Normalized ordered records, comparisons and assertion results use matching suffix. Native-before raw records preserved unchanged. Original reports document public example provenance, normalization and source clients. Normalization unchanged: phase return1/Ok(Continue) -> COMPLETE, native URI-return rows retained raw but omitted from normalized comparison. Transaction/phase association and ordered rule message ID/text/data retained.

Scope: finite local benign ordinary fruit-label pass/log fixtures only. No instrumentation, interventions, traffic, corpus, credentials, security research or broad compatibility claim. No full audit/error-log equivalence or storage-backend coverage claim. Physical-continuity shortfall is explicit, not represented as completed requirement. Source-only archive excludes executables, target caches and product checkout. Author should retain evidence in product Git for durable publication; exact /tmp physical files cannot be promised across managed turns.
