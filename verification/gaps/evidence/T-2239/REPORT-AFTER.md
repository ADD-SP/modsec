# T-2239 paired public-interface comparison

Participating Designer agent-5297; author evidence, NOT independent verification.

## Provenance and continuity

BEFORE Rust: actual task fork `7d86a62ff85ae688d389ff7f2fa8720cda1e6959`.
AFTER Rust: checkpoint `75bd9a0ce81400e05d757e91a11da3ff08899e5b`, clean detached disposable clone from `/workspace` at that exact SHA. No product files edited.
Native: original installed unmodified public v3.0.17 measurement retained from BEFORE (runtime recorded in raw records). Native was not rerun for packaging. Native source recompiled successfully AFTER but executable was not used for new observations.

IMPORTANT limitation: despite the prior preservation note, `/tmp/t2239` was absent upon resumption. Physical files did NOT survive across turns. Restored byte-for-byte from immutable BEFORE source artifact `82c338d9-f998-4108-b4bc-105812771512` (SHA256 `4120d6ae21144067b060fa4b91a4166ba1d4cf53d0f138595515b6d22bf46831`). All seven rule files and inputs.tsv pass the original inputs.sha256 checks. No rules/inputs/client sources were regenerated or changed. Within each paired measurement both clients consume the same physical files. Across BEFORE and AFTER only byte identity, NOT physical-inode continuity, is claimed. This operational shortfall was reported to author and Driver.

## Reproduction

Unpack source package at `/tmp/t2239`. Clone product into `/tmp/t2239/base`, detach exact desired endpoint. Use the original commands in REPORT-BEFORE.md for BEFORE. For AFTER:

```sh
git -C /tmp/t2239/base checkout --detach 75bd9a0ce81400e05d757e91a11da3ff08899e5b
(cd /tmp/t2239 && sha256sum --check inputs.sha256)
bash /tmp/t2239/run.sh after
python3 /tmp/t2239/assertions.py after
```

`run.sh after` reuses retained native-before.tsv and compiles/runs Rust source against the exact checkout. For a fresh independent native reproduction, run `run.sh before` first against the BEFORE endpoint; this deliberately replaces retained measurements, so retain the original evidence package separately. Do not run generate.py. Raw records, normalizer, assertions, inputs and source clients are included. Original public comment and its exact minimal rule block remain in package.

## Results

All seven configurations accepted on both engines. 37 ordered transactions per engine; AFTER repeats only Rust against preserved native records. All phases complete except the previously documented missing-TX control. Existing native method/URI witnesses and Rust typed inputs remain unchanged.

| Configuration | Native rows | Rust BEFORE | Rust AFTER | Ordered equality AFTER |
|---|---:|---:|---:|---|
| minimal-unbound | 91 | 64 | 91 | yes |
| minimal-bound | 106 | 106 | 106 | yes |
| altered | 91 | 64 | 91 | yes |
| sequence | 445 | 386 | 450 | no |
| selection | 446 | 419 | 456 | no |
| computed-empty | 111 | 111 | 111 | no |
| missing-tx | 111 | 77 | 77 | no |

Exact public unbound positive phase1/phase2 predicates now agree, with macro/count witnesses unchanged. Altered member/value/IDs also agree. Named bound control retains complete equality. Sequence retained/changed/present-empty and named-vs-unbound ownership assertions now pass. Sequence and selection differ ONLY by extra Rust rule974010 messages: negated plum predicate on a genuinely absent member; repeated rows are cumulative snapshots, not independent executions. No native-only records remain in those two configurations. This absent-negation mismatch existed BEFORE; AFTER does not resolve it. Present-empty is observably distinct and now passes.

Computed-empty and missing-TX are separately scoped controls; their existing mismatches persist and are not evidence that the literal-member predicate fix failed for present values. Their records must not be silently counted as agreement.

Native-derived assertions: native14/14; Rust BEFORE5/14, AFTER11/14. AFTER failing assertions: genuinely absent member has no negated predicate, computed-empty selected read plum, missing-TX selected read plum. Ordered whole-configuration agreement increased from1/7 to3/7. Assertions are distinct from complete observed behavior comparison.

## Checks and limits

Build: `cargo build --locked --manifest-path /tmp/t2239/client/Cargo.toml`, debug/default features, passed at AFTER endpoint; C++17 compilation with pkg-config passed separately. Execution and original input hashes passed. No product tests, Clippy, formatting, coverage, full workspace or Safety checks were performed/claimed. Versions and only allowlisted build settings are in versions-after.txt; match BEFORE compiler/library versions and build settings.

Normalization unchanged: return1/Ok(Continue) -> COMPLETE; native URI-return rows excluded but preserved raw; ordered transaction/phase/message information retained. Original native stderr and raw BEFORE observations remain available. No instrumentation, interventions, traffic, corpus, credentials or security research. Scope and exclusions in REPORT-BEFORE.md apply. This is finite public-message/return evidence, not a general compatibility claim or complete log-surface assessment.
