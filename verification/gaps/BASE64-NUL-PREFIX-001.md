# BASE64-NUL-PREFIX-001 — strict Base64 input terminates at NUL

- Category: semantic difference.
- Status: implementation corrected; independent review/revalidation and integration **HELD**. Not closed.
- Task: T-2790; original observation: PR #1334 / T-2776, checkout
  `58d1629e7c78b98d97de72707387fe1134b732cc`.
- Reproduced engine baseline: `5eac8011e6b3a0ae3a59c93b4ce746bd466910e6`.
- Corrected source: `0966a87cd`; complete executable evidence slice:
  `f01ff1226ac16a6b73ac362e895ec2bd850ba140`.
- Scope: strict `t:base64Decode` input prefix, full-original fallback on rejected
  prefix, and downstream byte transformations/operators in public transactions.
- Related open record: [UNIT-TRANSFORM-001](UNIT-TRANSFORM-001.md).
- [中文](BASE64-NUL-PREFIX-001.zh-CN.md).

## Original observation and conversion

The unmodified official zero-based `transformations/base64Decode.json#5`
record has JSON-decoded text `VGVzdENhc2U=\u0000VGVzdENhc2U=`
(the backslash-u is literal text at this step). The official UNIT loader's
`json2bin` performs x-then-u textual replacement, yielding 25 bytes:

```text
5647567a64454e686332553d005647567a64454e686332553d
```

Expected fixture and measured native output are both eight bytes,
`5465737443617365` (`TestCase`). Baseline Rust instead returns all 25 original
bytes. The corrected Rust component returns the native eight bytes.
The complete original record, its file digest and the conversion are preserved in
[official-record.json](BASE64-NUL-PREFIX-001/official-record.json) and
[conversion.json](BASE64-NUL-PREFIX-001/conversion.json). No official input or
expectation was modified. This record contains only ordinary inert text.

## Root cause and design

Unmodified v3.0.17 `Utils::Base64::decode` passes
`strlen(data.c_str())`, not `data.size()`, to the strict mbedtls decoder.
Its transformation changes the value only when that prefix successfully decodes.
Rust previously validated the full slice and rejected embedded NUL as an invalid
digit. The safe Rust correction bounds only the decoder's input view at the
first NUL, keeping the original `Cow` untouched for every rejection path.
It does not strip NUL globally, truncate fallback, change output length handling,
or change the length-aware forgiving decoder.

This applies to any byte slice, not fixture names, rule IDs, source paths,
or known values. A decoded NUL remains data: `AP8=\0ignored` yields `00ff`.
Empty prefix yields empty output, while an invalid/unpadded prefix returns the
entire original including its NUL and suffix.

## Reproduction and measured coverage

From repository root:

```sh
verification/gaps/BASE64-NUL-PREFIX-001/reproduce.sh /tmp/base64-nul-prefix
cargo test -p modsec --lib base64_decode --locked
cargo test -p modsec --test phase1 base64 --locked
```

The script compiles a temporary native client against the installed unmodified
v3.0.17 library and runs a Cargo example against the native Rust library.
No adapter integration, instrumentation, network traffic, or production linkage
to ModSecurity is involved. Native source paths, archive and Cargo.lock digests,
toolchain versions and runtime version are in
[environment.txt](BASE64-NUL-PREFIX-001/environment.txt).
The archive digest matches Appendix A. The two relevant native source files were
also compared byte-for-byte with their archive entries using `tar -xOf ... | cmp`.

[inputs.tsv](BASE64-NUL-PREFIX-001/inputs.tsv) supplies 20 ID/hex pairs
(`-` means empty input). Native output columns are:
ID, input length, input hex, output length, output hex, native conversion bool,
GET URI/header/phase return values + disruptive flag/status, equivalent POST
fields. Rust output has the first five columns followed by GET/POST `Outcome`.
A Rust transformation has no native conversion-bool public counterpart;
native conversion is recorded, **not** equated with ownership or a Rust return flag.

[baseline.tsv](BASE64-NUL-PREFIX-001/baseline.tsv) was obtained in a scratch
checkout of the full baseline SHA recorded in `baseline.sha`, by copying only
the diagnostic Cargo example and inputs into that checkout and running
`cargo run -p modsec --example base64_nul_probe --locked < /tmp/t2790-inputs.tsv`.
The production engine was unmodified. The baseline disagrees on the original
component and benign NUL-prefix transaction controls, not merely a test expectation.

Corrected [native.tsv](BASE64-NUL-PREFIX-001/native.tsv) and
[rust.tsv](BASE64-NUL-PREFIX-001/rust.tsv) agree on all 20 byte/length pairs and
40 transaction outcomes. Tested variants: empty/NUL-only/NUL-first, NUL at end,
valid/invalid suffix, repeated NUL, complete/unpadded/interrupted quantum,
invalid prefix, spaces/fold before NUL, decoded binary output and adjacent
SOH/high-byte/tab negative controls. The rule pipeline is strict decode →
uppercase → hexEncode → streq, then a chained method condition. GET matching
apple blocks with status 409/rule 27901; POST fails the chain. A shared ruleset
creates fresh transactions for each input. Both loaders reject an unknown
transformation; native per-phase return values and rejection are in raw files.

The checker asserts byte lengths, known answers, rejection/fallback controls and
chain results. Two deliberately corrupted output/outcome controls must fail.
Its own measured result is in `reproduce.log`. The first diagnostic attempt
using standalone rustc failed to locate Cargo's inherited dependency layout;
the executable was moved to a Cargo example and successfully rerun. No failed
attempt is counted as coverage.

Permanent component regression:
`transformations::tests::base64_decode_nul_prefix_and_full_value_fallback`
(borrowed and owned inputs, output length, binary data, chained transforms,
forgiving-decoder control). Permanent public regressions are modules in existing
`phase1` target:
`base64_nul::strict_decode_prefix_chains_and_isolates_transactions` and
`base64_nul::rejected_prefix_retains_suffix_for_later_transformation`.
The latter also covers full fallback consumed by removeNulls and loader error.

## Checks and limits

- Affected component command above: 4 passed (including existing layout
  regression cases); `component-tests.log`.
- Affected phase1 command above: 5 passed; `phase1-tests.log`.
- Clean uncached `cargo build -p modsec --locked`: passed in `clean=true`
  scratch (no preheat/shared sccache), baseline checkout plus exact source patch
  from `f01ff1226ac16a6b73ac362e895ec2bd850ba140`; `clean-build.log`.
  Inherited Linux GNU `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS=-D warnings`
  retained; no target directory deletion or flags override.
- Full workspace tests (including §2.1), affected all-target Clippy and nightly
  fmt: **HELD pending recorded job results**, tracked independently in PR.
- Independent original-counterexample/variant replay, Safety and review:
  **HELD**, not inferred from self-tests.
- Full UNIT/REGRESSION/CRS inventories, remaining transformation differences,
  random comparison campaigns, coverage thresholds and final acceptance:
  **HELD/out of this bounded repair**. No claim of complete compatibility.
  The parent UNIT record remains open.

## §6.2 dependencies and §6.4 complete affected-object inventory

Cargo.toml/Cargo.lock and all direct/transitive/build/dev dependency versions
are unchanged. No new dependency admission or production native dependency.
The C++ reference probe is verification-only and uses the existing installed
reference library; production decoding stays safe native Rust.

Direct new/modified unsafe functions, blocks, externs and unsafe impls: **none**.
The changed private `modsec::transformations::base64_decode` and public
`apply_transformations`/transaction routes use safe slices and owned vectors.
There are no project-owned unsafe marker impls affected.

Indirect project-owned unsafe/FFI byte consumers (length/content may change):
1. Safe `modsec::detector::detect_sqli(&[u8])`, its internal unsafe call to
   extern `modsec_detect_sqli`, C bridge in `crates/modsec/detector_abi.c`
   and pinned SQLi entry implementation.
2. Safe `modsec::detector::detect_xss(&[u8])`, its internal unsafe call to
   extern `modsec_detect_xss`, same bridge and pinned XSS entry implementation.

Both receive length-delimited slices after transformation; their contracts,
allocation/lifetime handling, zero-length local byte, concurrency assumptions,
C code and build inputs are unchanged. Dedicated Safety evidence is requested,
not substituted by this inventory. External pcre2 regex consumers and digest
dependencies also receive changed byte sequences via existing safe interfaces;
their versions and project-side interfaces are unchanged. No project-owned
XML FFI wrapper exists. The new diagnostic C++ client owns strings, rule sets
and transactions within each scope and frees intervention strings after use;
it is not production code. Second reviewer and dedicated Safety routing have
been requested through Driver; merge remains conditional on current-head reports.

## T-2837 reconciliation

The repair is already present on assigned main
`f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284` via PR #1340.
[TRANSFORM-BASE64-NUL-001](TRANSFORM-BASE64-NUL-001.md) now links this provenance
and additional boundary regressions/pristine native-paired author evidence.
Neither record is self-closed; independent reconciliation/revalidation remains
pending. No production decoder change is proposed in T-2837.
