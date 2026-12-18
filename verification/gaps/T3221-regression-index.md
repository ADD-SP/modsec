# T-3221 official REG run: bounded case-linked index

Status: inventory/index only; no root-cause or closure claims. Source archive: artifact `a1045fdf-f8f4-45c2-a39f-25cbcdc8f0b0` (4,952,015 bytes; SHA-256 `f5b5b0bf39905ab9ce4669617f6b13782dd6e7e81b20c6bd2a572e6b651c2208`), report `T3221-REPORT.txt`, paired raw `T3221-paired/results.jsonl`. Fixed repository SHA `0411ea6ebf8f0b3a209c3ceed72e084dc7f54364`. Upstream regression archive SHA `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; CRS reference commit `af4996c059bb1bdfc269f685b5c816d33027f242`, archive SHA `e3e97e79466a68fac2648ed9058c8780bc87be28b084322fa53886ffd5567ce0`; SHA256SUMS SHA `e61dcc37d1616f3262c17d0f6129e233d1fb78a20e252ada0a640558a332adeb`.

## Run and totals

Command: `cargo build -p modsec-reference-regression-replay --locked && python3 verification/modsecurity-regression/paired.py /opt/modsecurity-3.0.17/test/test-cases/regression --complete-inventory --rust target/debug/modsec-reference-regression-replay --output /tmp/T3221-paired`. Inventory was 780 `(source, ordinal)` identities. Native made 776 attempts: 742 transaction runs and 34 load rejections; native original predicates 776 pass, 0 fail. Rust original predicates: 161 pass, 553 fail, 62 held. These are predicate results, not a complete compatibility result. Top-level paired compatibility was held for all identities due `partial_observables_not_full_compatibility`; unprojected observables include complete logs/audit, captures/collections and metadata. Do not describe this as suite compatibility.

Rust failures by actual observable category (from `sides.rust.actual.kind`, not error-string inference): 161 `load_rejection` (no stage execution), 338 failed `acceptance` results (336 without and 2 with an error field), 54 `rejection` results. Rust held: 47 acceptance, 8 rejection, 7 `stage_execution_error`; plus four cases without a side result due prohibited remote resources. Held reasons and actual records remain in the raw artifact. Distinguish adapter noncoverage: top-level partial comparator held all; it is not an engine failure. Four native/Rust-unattempted identities are held, not substituted: `config-secremoterules.json#1/#2/#3`, `operator-ipMatchFromFile.json#3`, because remote-fetch resources are prohibited. Among attempted cases native original predicates had no deviation; no claim for the four held cases.

## Prioritized symptom buckets (not root causes)

Counts below are Rust predicate failures by original source, prioritization only. Specific failed identities are every ordinal in the stated ranges/list; full source+ordinal index and expected/actual fields are in `T3221-paired/results.jsonl`.

| Priority | Source | Failed count | Failed case identities | Why investigate |
|---|---|---:|---|---|
| 1 | `request-body-parser-multipart.json` | 46 | #1–19, #21–24, #26–41, #44, #46–48, #54–56 | Largest concentration; inspect stage actuals and expected assertions individually before asserting a parser defect. |
| 2 | `variable-GEO.json` | 18 | #1–18 | Concentrated public variable behavior; compare actual variable-derived outcomes. |
| 3 | `auditlog.json` | 13 | #1–12, #14 | Audit/log observables are explicitly outside full projection; separate comparator coverage from behavioral failure per case. |
| 4 | `operator-inpectFile.json` | 10 | #1–10 | Operator-focused cases; load/stage/actual records required to distinguish unsupported dispatch from incorrect match behavior. |
| 5 | `variable-MULTIPART_FILENAME_CHARSET.json` | 10 | #1–10 | Multipart variable behavior; tied with `variable-MULTIPART_STRICT_ERROR.json` #1–10 (10). |

Other notable concentrations: `operator-rx.json` 9, `variable-XML.json` 9. Reconcile each identity before linking to existing gap entries; similar names or outcomes do not establish shared cause.

## Identity-level source of truth and limitations

Every source fixture has `source_sha256` in each JSONL row; rows have `case_id`, `expected`, Rust/native assertion, Rust kind/error/status/stage results, held reasons and actual observations. Full bounded per-case projection artifact: `T3221-per-case-index.jsonl` (artifact `6636c40c-f791-4875-831a-3dc9e6d4a231`, SHA-256 `9b8ed0b5db77babdf4a7c0faa4cdfdfbbb3bd74d9b4efc1881d616f2df099abb`). Raw records should be consulted for exact actuals; this document deliberately avoids copying large debug/audit payloads. The paired harness reported no `summary.json`; `results.jsonl` is authoritative. No official tests were rerun for this indexing task. This index registers observations only; no gap is marked fixed/closed.
