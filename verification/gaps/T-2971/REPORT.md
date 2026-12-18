# T-2971 integrated v3.0.17 original regression comparison

## Scope and result

This is a current-revision verification report, not a compatibility or full-coverage claim. At Rust project revision `dec73c2b93e33a1a92050b6922a83998cacdfb9a`, the complete local v3.0.17 regression directory used by the T-2933 paired campaign was replayed with the existing public-Engine batch adapter. All 780 paired campaign identities have an exact source-file/ordinal crosswalk to the current run. The separate assertion crosswalk preserves 1,418 original expected predicates by stable identity; it does not reinterpret unsupported assertions as passes.

The previous paired report had 780 held overall: 776 paired partial observations and 4 explicit external-resource exclusions. The latter remain excluded; none were rerun. Of the 776 Rust paired observations, there were 78 explicit `error_log` holds for unavailable server log rendering, 15 `error_log` assertions not reached because the upstream load branch was not reached, and 8 held because execution was incomplete. The current runner completed 780 records: 551 `all_phases_observed_incomplete`, 214 `rust_rejected`, and 15 `stage_execution_error`. It produced no error-log observation channel. Therefore all 101 supplied `error_log` assertion fields in the previous paired results remain unevaluated by the current adapter; the 78 formerly held `server_log_rendering_unavailable` cases map to 71 current engine acceptances and 7 current engine rejections (same acceptance/rejection kind as the prior Rust observation). This distinguishes an adapter observability limit from an engine load/execution outcome; it does not establish whether any error-log predicate is true.

Across every original expected assertion (including nested/multiple assertion keys), the current output provides 117 `http_code` matches, 4 `http_code` mismatches, 35 `parser_error` mismatches, and 1,262 not-evaluated assertions. Those counts are predicate disposition counts, not case pass rates. The 39 mismatches are preserved individually in the crosswalk. Most are parser-diagnostic predicate mismatches; they are not a broad assertion compatibility verdict. No baseline-held case is upgraded to passing.

## Identifiers and retained evidence

* Prior paired evidence archive: artifact `6f826f81-b552-47f3-b242-c5aa1a31c535`, SHA-256 `6446a26d771fcc04c0cc29ef851031cb1cac19f90dfe95778d62490be22654a3` (T-2933 full 780 paired results).
* Current raw Rust records: artifact `9b2c8c75-9a79-46d4-a15f-80349ce24794`, SHA-256 `ae2827bc7878bc94f9ed9957bd3394f99c93d19dbf9b656a42cd33d67de42496`. Includes original fixture record, source digest and byte range, exact rule bytes, adapter observations, expectations, per-field disposition, and runtime/producer hashes for each case, plus summary.
* Assertion crosswalk: artifact `d3bb32eb-8b68-4fad-9e24-1c8b33b6f9ec`, SHA-256 `c9f2f0124e8effb10ba7c5549ecb8037f0d6d87755b8b8fb8c5e905acdabfd45`. One record for each original assertion with source identity, old Rust assertion outcome, current engine case result, current assertion status and paired aggregate hold.
* Machine-readable summary: artifact `6d17f92b-ae67-4351-a448-2c7da2e7961a`, SHA-256 `9533f7b32ad8b3fe13a4acbfed75746ed92d42a628f47f5eecaeaee3ebadeb35`.

The current corpus contains exactly 780 records at this comparison boundary. No other official unit/regression suite, CRS tests, external-resource cases, or unlisted cases are claimed as run. Original exclusions and fixture inputs/expectations were not modified.

## Reproduction and environment

From repository root at the revision above, with the installed unmodified reference v3.0.17 and its local corpus:

```sh
python3 verification/reference-regression/run_rust_batch.py /opt/modsecurity-3.0.17/test/test-cases/regression > /tmp/t2971-rust.jsonl
```

The runner builds the replay client using `cargo build --locked --quiet`; it then sends each fixture through one public Engine child process, creating an independent transaction per fixture. It retains the upstream per-case `SecDebugLogLevel 9` as provenance but explicitly records that this directive was not applied to the Rust engine. The source corpus SHA can be reconstructed from per-case `source_file_sha256`; e.g. `action-allow.json` is `79d57c28473fd4ea0c51a27142b62e58ebeedebdf24f91ed472a0b9fce670446`. `pkg-config --modversion modsecurity` reports `3.0.17`; `pkg-config --cflags --libs modsecurity` reports `-I/usr/local/include -lmodsecurity`. The system had `RUST_VERSION=1.100.1`, `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_TEST_DEBUG=0`, `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS=-D warnings`, `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS=-D warnings`, and `RUST_TEST_THREADS=2`; `RUSTC_WRAPPER=sccache`. The captured producer record contains exact Cargo.lock, binary, and adapter digests.

## Gap / limitations

`error_log` assertions are unobserved because the Rust public adapter does not expose server-side error log rendering. They are not engine failures inferred from missing output, nor passes. Other expected keys such as `debug_log`, `audit_log`, and `redirect_url` are not generally mapped to verified current public observations, hence remain `not_evaluated`; only fields with an explicit mapping can be evaluated. Stage observations do not imply fixture assertions passed. The current 15 stage-execution errors are not complete transactions. The 35 parser predicate mismatches and 4 status mismatches are retained as failed predicates needing triage; this report does not attribute each to a particular engine-vs-adapter root cause beyond the raw evidence.

No production files or dependencies changed. No traffic or external-resource tests were used. No coverage claim is made for tests that were not run.
