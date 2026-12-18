# Authenticated ordinary transformation execution

This verification-only vertical slice is separate from the historical
`replay_transformations.py` report and from operator work. It changes no engine,
hook, original source, inventory, expected value, Rust dependency, or native
wrapper. It is **not a full UNIT completion or compatibility claim**.

## Reproduce

In the authorized offline image, from the repository root:

```sh
bash verification/unit-replay/reproduce_transformations.sh /tmp/transform-evidence
```

The script uses inherited Cargo flags, locked dependencies, the unchanged
`reference_runner.cpp`, and the real Rust `factory-transform-*` byte interface. Its
native client invokes the original installed v3.0.17 transformation component
with a fresh test context/transaction. No network traffic or hooks are used.
Runtime `whoAmI`, pkg-config version, library/source/archive hashes, compiler
versions, relevant environment, commands, source snapshots and raw process
requests/results are retained. Client sources are tracked in Git. Tests inject
transport faults only to test the judge, never to stand in for native behavior.
Set both `TRANSFORM_RUST` and `TRANSFORM_NATIVE` when running the Python test
alone; otherwise its real-client KAT explicitly skips. The reproduction script
sets both and also persists twelve synthetic KAT records.

## Binding, conversion and assertions

The snapshot uses #1313's `modsec-unit-source-snapshot-v1` envelope: original
bytes in base64, their SHA-256 and source identity. Every source must match the
pinned `sources.json` checksum and count. Every inventory case must match its
original zero-based source position, with no duplicate/missing occurrences.
Legacy one-based ordinals are separately recorded. All 35 original files and
381 occurrences are authenticated; no source is rewritten or compacted.

Conversion follows `test/unit/unit_test.cc`: JSON-decoded UTF-8, repeatedly
replace all occurrences of the first textual `\\xHH` match, then `\\uHHHH`,
using the low byte of the consumed hexadecimal prefix. YAJL C-string assignment
truncates JSON-decoded NUL before this conversion; conversion-produced NULs
remain bytes. Undefined sscanf conversions are held, not interpreted.
Original fields and converted input/expected hex remain distinct. Tests cover
empty, literal UTF-8, high bytes, low-byte truncation, partial hex, recreated
escapes and indeterminate conversion. No name allowlist, ASCII restriction or arbitrary input-length limit is applied.

`TransformationTest::eval` discards the component's boolean and constructs
`{1, output}`; `check` compares output only. Fixture `ret` is preserved as an
internal, unasserted expectation, **not** synthesized from byte identity.
The native client likewise does not return that boolean: `component_return`
is explicitly null/unobserved. Actual child process return codes are retained
separately. Output assertions compare each side to the unchanged expected
bytes; compatibility separately compares reliable actual byte results. A
shared failed assertion could therefore still be byte-compatible.

Native correlation ID, echoed input, record count, framing, status and hex are
validated. Launch errors, timeouts, malformed/truncated results and nonzero
process exits produce held/error records, never passes. Raw stdout, stderr and
request bytes are base64 encoded. Unsupported types/names are explicit held
classifications. All nonexecuted cases have null compatibility and no inferred
output. Source authentication failures abort without publishing a suite result.

## Expanded execution and measured results (T-2776)

Built on merged #1322 and #1323: the corrected factory transport resolves the
same unchanged name on both sides, including upstream generic fallback for
unknown names. Every eligible ordinary original byte fixture executes. Protocol
name delimiters and unsupported fixture shapes remain explicit HELD reasons;
none of the original names fails this check. Conversion alone grants no credit.

At `e0e6d8be933755fbaf9209a8788407b0466f984e`, job
`job-0000000000004802` measured **380 executed / 381 occurrences**, across
35 authenticated sources: **379 byte-compatible, 1 incompatible, 1 HELD**.
Native output assertions: 369 pass / 11 fail; Rust: 368 pass / 12 fail.
The eleven shared failures are `phpArgsNames` fixtures: native generic fallback
returns unchanged bytes, contrary to their expected changed output. These are
upstream expectation deviations, not eleven passes. No fixture is altered.

`base64Decode.json#5` differs after conversion introduces a NUL: native returns
`TestCase`; Rust retains the encoded input including the NUL. See
`verification/gaps/TRANSFORM-BASE64-NUL-001.md` for original and reduced evidence.
`escapeSeqDecode.json#5` remains **HELD**: `\\xga` matches the upstream conversion
regex but sscanf consumes no hex digits, leaving the native value indeterminate.
Both input and expected-output conversion failures are recorded independently.
No deterministic bytes or compatibility are invented for that occurrence.

Evidence artifact `d59c73b9-3657-4134-a5bb-ecd803217146`
(SHA-256 `fe1339e3b1091d85f4ee21a4c2c8f1e5f17ac9ba9a36773c6869916a3969729e`)
contains exact source snapshots, per-occurrence raw inputs/results/assertions,
twelve real-client KATs, four malformed-request diagnostics, commands, versions,
allowlisted environment and archive-vs-local source checks. Archive SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
pkg-config/runtime identify v3.0.17. This is not full UNIT completion.
The evidence revision differs from the publication revision only by removal of
an accidental root diagnostic file and documentation/evidence additions.

## Checks and exclusions

- Locked build and all affected Rust tests: job above (20 + 3 + 14 passed).
- Python normal/boundary/error, authentication, fault injection and real-client
  controls: 10 passed in that job. Malformed output cannot become a result.
- Clean container, locked build: artifact
  `13382c84-993c-4167-91df-28cdadb74679`, tested baseline
  `41cff9b5c` with identical Rust source and Cargo.lock (no Rust changes here).
- `cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings`:
  passed at `bba90103dd43b0c4be5f181dfa4d2780bfbe372e`.
- `cargo +nightly fmt --all -- --check`: passed; no Rust files changed.
- No production engine change; §2.1 engine regressions are unaffected. No
  workspace-wide completion, randomized compatibility or coverage claim.

## Safety and dependencies

New/modified unsafe fn, safe fn containing unsafe, unsafe impl, FFI wrappers,
contracts, generic invariants and dependencies: **none**. New code is Python
and a reproduction shell script. The shell's version-only C++ client calls
`ModSecurity::whoAmI`; it changes no wrapper or upstream code. The Rust
byte transforms use their existing safe public API; the unchanged C++ client
uses its existing owned context/transaction lifecycle. No pointer, buffer,
concurrency or lifetime boundary is added or altered. Existing FFI elsewhere
in the linked engine is not new coverage or a new safety proof. Reviewer and
Merger must independently recheck this affected-object assessment.

§6.2: no new or upgraded direct, transitive, build or dev dependencies; Cargo.lock unchanged. §6.4 direct and indirect affected inventory is empty: only Python fixture conversion, process dispatch, result judgment and shell evidence capture changed. Existing native client and Rust factory/component implementations are unchanged. No unsafe/FFI contract or invariant changes; no new safety proof is claimed.

### T-2808 residual conversion review

The original `escapeSeqDecode.json#5` hold is now protected by a source-checksum-
bound no-dispatch regression and minimized conversion input, not guessed bytes.
Both original input and output conversions remain independently indeterminate.
See `verification/gaps/UNIT-RESIDUAL-ADAPTATION-001.md` and the residual follow-up
in `PAIRED-OPERATORS.md`. Eleven transformation tests pass with real clients and
no skips; no transformation compatibility/deviation record is overwritten.
