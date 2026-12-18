# T2843: pinned offline REG inventory execution

Author evidence, not independent review, suite completion, or compatibility
acceptance. Production Rust is exactly fixed main
`f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284`. Measured verifier revision:
`2f2b743a11d6bf3b0796526d72df09b12a025a67`. Subsequent evidence/documentation
commits change no measured code. No original input/expectation or reference source
was edited; no instrumentation or external traffic was used. No Gap is closed.

## Result and remaining boundary

All **780** originals are indexed. **776** have actual native and Rust attempts
(including explicit engine load rejections and transaction errors), versus 311 in
T2809. Four require prohibited external resource fetches and remain unexecuted:
`config-secremoterules.json#1`, `#2`, `#3`, and
`operator-ipMatchFromFile.json#3`. No downloaded resource, substituted URL, or
fabricated rejection is counted. This is **not** a completed §2.2/§5.2 REG run.

The 776 native original assertion aggregates pass. Rust aggregates: **120 passed,
568 failed, 88 held**. These are original predicate results on actual subjects,
not full semantic compatibility verdicts. Native parser rejection bypasses later
assertions as upstream does (34 records). No native failed predicate remains to
confirm as a reference expectation deviation: `T2843-reference/results.json` is
empty, not evidence of an additional 776 pristine executable runs.

Comparison coverage: 513 partial transaction comparisons, 227 load-only, 36
incomplete Rust executions. Within the compared subset: load acceptance 547 same /
193 different; status and phase intervention each 469 same / 44 different;
ordinary retained messages 500 same / 13 different; classified messages 443 same /
70 different. Missing observations are not equal. There are no reported harness
faults. The 36 incomplete executions retain explicit Rust client/API errors and
all reached observations; they are held, not successes or invented late results.
See `cases.jsonl` and `summary.json` for every original's scoring and coverage.

## Adapter design

`--complete-inventory` is a privileged, **pinned official fixture mode**, not a
sandbox for arbitrary rules. Existing bounded mode and entry points remain.
Validate the Appendix A archive hash and byte-for-byte installed JSON/resources;
reject a different/edited inventory. Unchanged rules now exercise local includes,
file operators/scripts, Lua, multipart/XML, persistent actions, audit destinations,
and other formerly excluded syntax even when Rust rejects it. Preserve version,
enabled and resource metadata; pristine REG reads version bounds but does not use
them to gate execution. Feature availability comes from the installed build.

Each side/case starts from the same disposable chroot template, uid/gid 65534,
`/test` cwd, pristine `test/test-cases`, local executables/libraries and image
passwd fixture. Seccomp denies socket/socketpair/connect, inherited by script
children; local exec is allowed. File/CPU/time bounds fail closed. Commands,
environment, resource hashes and resulting fixture files are saved. Filesystem
state is reset between originals, matching separate upstream transactions rather
than inventing a cross-case persistence sequence. The adapter is single-threaded;
Python pre-exec isolation is not a general multithreaded execution facility.

Both clients retain actual phase bodies/headers, intervention status/URL, existing
public messages/debug, and audit observations. Native reads the configured audit
file after processing; Rust uses its real public serializer with synthetic host
context, retaining structured message metadata, TX assignments and host deliveries.
No output is manufactured from an expected pattern. Header comparison ignores
name casing/order but preserves duplicate multiplicity. Missing body/phase frames
are held, and present-empty differs from missing. Raw outputs remain unchanged.
Redirect expectation metadata remains `not_asserted` under upstream's contract.

**Unfinished observation work:** there is no equivalent native full metadata/TX
projection, complete Rust server-error renderer, or semantic audit normalizer.
Audit raw equality is informational only, never a compatibility pass. Bodies may
differ at early stages because of existing host attachment/projection behavior;
raw snapshot differences do not by themselves establish a production root cause.
Native integer returns and Rust typed outcomes are retained, not equated. Full
captures/collection semantics, log association/normalization, timing/expiration
and all host-visible metadata still need an equivalent contract. Debug predicate
failures on bounded Rust diagnostics are real failed original assertions, **not**
a blanket internal-only waiver or proof that all affected behavior is wrong.
Internal-only classification requires individual investigation. Load/status
counterexamples and incomplete host/API paths likewise remain open, not self-waived.

## Predicate correction and tool controls

Reading pristine `Utils::Regex` showed REG predicates require PCRE DOTALL and
MULTILINE, unlike the existing unit helper's defaults. Enable these only in the
REG helper build; preserve UT behavior. The earlier author run at `e33f0833a` is
superseded for all predicate verdicts, including its apparent native failures.
This corrected run supersedes neither T2809 nor T2812 evidence on other SHAs.

Known-answer tests cover multiline/DOTALL versus deliberate nonmatch, unchanged
inputs/version metadata, refusal of altered inventories, forbidden remote loads,
network denial/unprivileged confinement, retained file effects, real audit/body/
duplicate headers, deliberately wrong status, and missing/mismatching channels.
No production Rust, dependencies, lockfile, FFI contracts or project Rust unsafe
objects are added/changed/indirectly affected; Rust verifier additions use safe
public APIs. Standalone C++ calls the unmodified public reference API.

## Evidence and reproduction

Full archive artifact: `1dfb5f0d-cfdb-411c-801a-e05eca5b29bb`,
name `T2843-corrected-inventory-and-locked-checks`, 4,336,941 bytes,
SHA-256 `2c99150137bbce2b9296d4c7bb0603714e0249bf54f7ffee0a948850380461f0`.
Job `job-0000000000004937`, measured revision above. The archive contains:

- `T2843-paired/results.jsonl`: 780 originals, full inputs/presence/expected,
  both actuals, raw stdout/stderr, assertion subjects/verdicts and comparison limits.
- `inputs/`, `sources/`, `effects/`, `manifest.json`, `isolation.json`: exact
  framed inputs, verifier source snapshots, file bytes/modes, source/binary/lock
  hashes, link/runtime versions, per-case commands/cwd/uid/environment.
- `T2843-reference/`: confirmation runner output (no failing native candidates).
- `T2843-checks/`: build/test/example/fmt/Clippy logs and exit status.

The Git index's `evidence_line` addresses the same numbered raw results line;
`raw_sha256` binds each side's JSON raw object (sorted keys). Original source hashes
bind records to the archive. Raw logs retain IDs/timestamps; no timestamp/ID
normalization is claimed. Environment: Linux x86_64 glibc 2.41, rustc 1.100.1,
reference pkg-config/runtime 3.0.17 linked from `/usr/local/lib`. Exact builds and
feature flags are in the manifest/isolation records. Use Appendix A image with
root/chroot and libseccomp available:

```sh
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression --complete-inventory \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/T2843-paired
# Exit 1 is expected: failed assertions and incomplete comparison are NOT waived.
python3 verification/modsecurity-regression/confirm_reference.py \
  /tmp/T2843-paired/results.jsonl /tmp/T2843-reference
cargo test --workspace --locked
python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'
python3 -m unittest discover -s verification/reference-regression -p test_rust_batch.py
cargo run -p modsec --example three_transactions --locked
cargo +nightly fmt --all -- --check
cargo clippy -p modsec-reference-regression-replay --all-targets --locked -- -D warnings
```

All commands except the deliberately nonpassing paired inventory exit 0. Both
Python suites run 57 tests. Workspace regressions and three-transaction example
pass. Locked checks use inherited Cargo settings; no target cache is removed.
This author run is not independent clean-build/review evidence. Broad Clippy,
coverage thresholds and final acceptance are not claimed here.
