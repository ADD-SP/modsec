# Participating fixed report prototype (not independent verification)

## Integration

Apply the accompanying two small patches to `inventory_report.py` and this crate's
`Cargo.toml`; add the four new source files at their recorded relative paths.
Keep existing `src/main.rs`, `native.cpp`, coordinator and tests unchanged.
This adds a separate binary, not a replacement entry point. No production or
Cargo.lock changes, dependencies, public corpus admission, PR or commits.

The existing strict batch path identifies `run_batch.py`, `run_fixture.py`,
`run_rust_batch.py`, the replay manifest and replay binary. Ordinary-label
consumers cannot honestly claim those identities. Instead the prototype gives
`inventory_report.report` an explicit, closed `ordinary-fixed-fruit/v1` dispatch.
The new branch requires `strict_rust_source_binding=True`, checks the immutable
one-rule source and four occurrence-bearing transaction declarations, validates
each envelope against its raw parse, local consumer source, lockfile, runtime
binary and native installed-library hashes, then calls the existing
`stage_projection.project_pair`. It does NOT fabricate batch envelopes, change
batch admission or use asserted labels as native observations.

The native executable has no arguments, reads only adjacent fixtures.rules,
checks exact immutable bytes BEFORE loading, and uses the installed public C++
API. Rust embeds those same bytes, verifies the same constant before loading,
and uses the public Rust API. Both reuse one ruleset and create four fresh
transactions in GET pear / POST pear / GET pear / GET apple order, all at
`/fruit/item` with `X-Fruit`. No intervention API, internal intervention fields,
real fixtures, network requests, instrumentation or extra rule inputs are used.

## Reproduction

In a disposable repository copy with the source additions and patches:

```sh
RUSTFLAGS='-D warnings' cargo build --locked -p ordinary-labels-rust --bin ordinary-labels-fixed-rust
g++ -std=c++17 -Wall -Wextra -Werror verification/reference-regression/ordinary-labels/fixed_native.cpp $(pkg-config --cflags --libs modsecurity) -o "$PWD/native"
python3 verification/reference-regression/ordinary-labels/test_fixed_report.py -v
RUSTFLAGS='-D warnings' cargo clippy --locked -p ordinary-labels-rust --bin ordinary-labels-fixed-rust --no-deps -- -D warnings
cargo +nightly fmt --all -- --check
```

The test retains exact stdout/stderr, return codes, source declarations, every
message and ordered native call result in `measured-report.json` at repository
root. That local generated observation file and both binaries are NOT part of
this source-only artifact. The test does not build or launch other consumers.
The scratch prototype removed unavailable, unrelated workspace member entries
only in its disposable root Cargo.toml; do not carry that scratch-only edit to
integration. Existing Cargo.lock bytes were unchanged.

## Actual tested results

Source origin inspected: d51f6b1e69ef31fa880991cc476f0ba2b0d32a51. Additional
T-2137 checkout verified 1ba34cca9824e501fa0da34853fda1a6e890f53a; no sources or
private artifacts from it are included. Tests apply to the delivered source
hashes, not a published commit. No primary checkout edits or commits were made.

- Locked targeted Rust build: PASS.
- C++17 public-client build with -Wall -Wextra -Werror: PASS.
- Six Python test methods, including measured match/no-match and all negative
  subcases: PASS (6 run, 0 failed). Native runtime: ModSecurity v3.0.17 (Linux).
- Native and Rust message counts independently measured: `[0, 1, 0, 0]`.
- Matching message independently measured on both sides: rule 6501,
  message `fruit method`, logdata `method-data`, ordered tags
  `[fruit:synthetic, fruit:ordered]`.
- Native connection/URI/header/request_headers calls all returned 1 for each
  transaction. Rust request_headers returned `Ok(Continue)` four times.
- Eight observed comparisons: message_count and full ordered messages equal
  at four occurrences. Five other requested fields per occurrence remain
  invalid_or_missing, NOT equal. Native outcome, status, host effects and
  intervention are not observed. Native integers are not mapped to Rust results.
- Negatives on copies of measured envelopes: absent/duplicate envelope,
  input/raw/projection detach, source/binary digest mismatch, occurrence
  reorder, source/declaration reorder, absent/wrong assertion; all behaved as
  asserted. Missing/wrong assertions never changed actual field comparisons.
- Targeted Clippy with -D warnings: PASS.
- Formatting initially failed for the new Rust source only. Formatted it,
  reran formatting first (PASS), then rebuilt changed source and reran affected
  measured tests (PASS). Final cargo +nightly fmt --all -- --check: PASS.

Tool versions: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1
(3acc79c0c 2026-11-05), GCC 14.2.0, Python 3.13.5; pkg-config modsecurity 3.0.17.
Cargo.lock SHA256: 0ed6d49e6f7b7a7e2a19a02d8130f281ad7a87d8278fde1d1d37f7def6843140.
Reference source archive SHA256:
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
No dependency changes; this handoff does not claim a fresh dependency audit.

## Limits and next work

This is a narrow working prototype for primary author integration, not a
published or independently reviewed patch. Hashes bind local artifacts, not a
cryptographic proof of execution. Declarations and caller assertions remain
separate from parsed raw observations. Native and Rust selected public rule
messages are compared; complete audit/error log equivalence, later phases,
captures/collections and host-visible effects remain unobserved. Empty message
lists prove this observed log channel is empty, not all internal rules failed.
No suite, stage-switch, broad engine regression or compatibility credit.

Retain independent review and appropriate targeted regressions at integration.
Standing guidance: track build, tests, Clippy and formatting independently with
command/revision/configuration/scope/outcome; fix formatting and rerun it first,
reuse valid unaffected results, and do not automatically rerun workspace tests.
Group related Rust tests in shared targets/modules, retaining test selection and
isolation. cargo audit/cargo deny are optional; required dependency provenance,
license/advisory checks and release age constraints still apply to changes.
