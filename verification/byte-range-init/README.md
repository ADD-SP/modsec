# Strict byte-range initialization receipts (T-2982)

No production change is justified by original `validateByteRange.json` zero-based
ordinals 1–3. Native v3.0.17 initialization **fails**, not succeeds. Operational
SecRule loading rejects their empty/`xxx` operands on both implementations.
The official UNIT runner ignores `init`'s return (`test/unit/unit.cc`,
`OperatorTest::init`), then evaluates the constructed native component. The
constructor zeroes its entire table; native observed results are true, true,
false. All three original native assertions pass despite failed initialization.

The original NUL JSON string in ordinal 3 is assigned from `YAJL_GET_STRING`
through a C-string to `std::string` in `unit_test.cc:123`; its effective UNIT
input is empty, not a one-byte NUL. Original records and expectations are retained
in `evidence/observations.json`, alongside effective bytes and raw outputs.

The strict Rust `ByteRange::parse` rejection is retained. This probe does **not**
call the existing feature-gated `initialize_component` projection. Rust component
verdict and original assertion remain null/not-evaluated after rejection. Thus
this evidence establishes matching operational rejection, **not** paired UNIT
boolean coverage, registration receipts, whole-engine equivalence or gap closure.
Historical projection evidence and shared residual/accounting files are untouched.

## Reproduction and scope

From the repository root: `bash verification/byte-range-init/reproduce.sh /tmp/range-check`.
Only offline local benign configurations are used. The Python script authenticates
the original source against the pinned inventory digest. Native links only the
unmodified installed `/usr/local` 3.0.17; no oracle instrumentation, hooks,
external requests or production dependency on verification tools.

Six paired normal/boundary controls cover uppercase endpoints, out-of-range
text, full-byte configuration, empty input and a singleton. Three error controls
cover 256, descending range and partial initialization failure. Four process
fault controls (missing arguments and quote-containing parameter on each side)
require nonzero exit and no observation. Invalid Rust components are never
retained/evaluated; null means unavailable, never a fabricated false verdict.
The native probe evaluates only the safe initialized table as official UNIT does;
failed ruleset loads never create an operational transaction. Operational probes
observe load and intervention presence, not complete log/offset/phase-return
compatibility or all §5.3 projections. Empty operand native rejection is parser
syntax rejection; Rust reports a typed range error. Both prevent rule admission.

`evidence/official-unit.log` independently runs the unmodified installed official
runner on this entire benign file: 8 executed, all original assertions passed.
It is not a full official-suite run. Discovery/base is
`74115c2e6c7020791cda7ed72105c2ab9c880e89`; executable sources and measured
observations are bound to `fdc987ff6241012ff52e3a0ee169ae050906383a`.
Later changes only add evidence/docs. No engine or dependency changes; engine
clean-build requirement is not triggered. Tests inherit Cargo settings, locked
offline dependencies and target `-D warnings` configuration. Linux x86_64,
rustc/Cargo 1.100.1, ModSecurity 3.0.17; exact library/archive/lock digests are
recorded by reproduction. No new third-party dependency (§6.2 not applicable).

## Checks and limits

At the source SHA above: focused Rust KAT 1 passed; focused engine tests 2+1
passed; §2.1 1 passed; existing unit-replay package tests passed (raw per-target
counts in `evidence/regressions.log`). Build, native C++ warnings-as-errors,
Clippy and nightly formatting passed separately. The accidental `reusable`
filter selected zero tests and is **not** evidence; the correct §2.1 test was
subsequently run and retained. `cargo llvm-cov --offline --locked -p
modsec-unit-replay --bin byte-range-admission --summary-only` measured 47/55 lines,
85.45%, for this Rust probe; uncovered lines are CLI argument/error/output paths.
Subprocess controls test these separately, without coverage attribution. No
engine/global coverage or Python/C++ line coverage measurement is claimed.

Direct/indirect project unsafe impact inventory: none. This verification-only
client adds no unsafe/FFI blocks or impls, modifies no production path, contract,
lifetime or generic invariant. Existing Engine loading is invoked unchanged;
there is no new reachable production unsafe behavior. The C++ reference client
uses the pre-existing oracle, not a production Rust FFI wrapper. Independent
review remains required. Structured record:
`verification/gaps/T-2982-BYTE-RANGE-INITIALIZATION.json`.
