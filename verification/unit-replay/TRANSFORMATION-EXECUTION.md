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
`reference_runner.cpp`, and the real Rust `transform-*` byte interface. Its
native client invokes the original installed v3.0.17 transformation component
with a fresh test context/transaction. No network traffic or hooks are used.
Runtime `whoAmI`, pkg-config version, library/source/archive hashes, compiler
versions, relevant environment, commands, source snapshots and raw process
requests/results are retained. Client sources are tracked in Git. Tests inject
transport faults only to test the judge, never to stand in for native behavior.
Set both `TRANSFORM_RUST` and `TRANSFORM_NATIVE` when running the Python test
alone; otherwise its real-client KAT explicitly skips. The reproduction script
sets both and also persists six synthetic KAT records.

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
remain bytes. Undefined sscanf
conversions and the adapter's conversion limit are held, not interpreted.
Original fields and converted input/expected hex remain distinct. Tests cover
empty, literal UTF-8, high bytes, low-byte truncation, partial hex, recreated
escapes and indeterminate conversion. Only ordinary ASCII/empty cases execute.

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

## Deliberate execution boundary and results

The execution policy allows only original `base64Encode`, `hexEncode`, `length`,
`lowercase`, and `trim` fixtures with at most 128 ASCII letters/digits/spaces,
including empty input, with ordinary fixture fields. In the pinned inventory
this selects **17 executed cases; 364 remain held**. The measured 17 cases
pass both output assertions and match byte-for-byte. Six locally authored
known-answer controls exercise the same real clients, including empty output.
There is no assertion that the remaining 364 ran, passed, completed, or are
compatible. The converter's processing of their metadata is not execution.
Expanding the policy requires a separately reviewed benign scope.

The direct public component mapping is valid only for these five exact names.
It does not approximate unknown native factory bindings. The existing
`factory-transform-*` transport has a prefix slicing defect; see
`VERIF-FACTORY-TRANSFORM-PREFIX-001.md`. The first real-client KAT exposed this;
its failed exploratory results were not promoted as compatibility evidence.
This client bypasses that branch, rather than modifying shared Rust code.

## Safety and dependencies

New/modified unsafe fn, safe fn containing unsafe, unsafe impl, FFI wrappers,
contracts, generic invariants and dependencies: **none**. New code is Python
and a reproduction shell script. The shell's version-only C++ client calls
`ModSecurity::whoAmI`; it changes no wrapper or upstream code. The five Rust
byte transforms use their existing safe public API; the unchanged C++ client
uses its existing owned context/transaction lifecycle. No pointer, buffer,
concurrency or lifetime boundary is added or altered. Existing FFI elsewhere
in the linked engine is not new coverage or a new safety proof. Reviewer and
Merger must independently recheck this affected-object assessment.
