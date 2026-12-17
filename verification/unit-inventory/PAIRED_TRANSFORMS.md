# Paired synthetic transformation report

`paired_transforms.py` and `test_paired_transforms.py` pair measured output from the
test-only native transformation dispatcher and Rust unit-replay transformation
adapter. The private source is written once per report invocation and contains
the canonical declared case list; its digest is rechecked before every paired
observation. Each producer is separately bound to that digest and entry ordinal,
and its observed input must match the declared case. Missing, stale, shifted, or
mutated-source observations are unavailable rather than admitted as actuals. Each row retains its source identity/ordinal, source and input SHA-256,
expectation state for each producer, raw expected values, actual output bytes
(hex, with the empty byte string represented as `""`), and comparison verdicts.
An output is not inferred from an expected value. Byte equality is independent of
each producer assertion against the fixture expectation, including a wrong
expectation. A failed Rust transport retains
base64 stdout/stderr and becomes unavailable, not an assertion failure.

For the fixed ordinary cases at ordinals 0, 1, and 13, the test also omits
the source `output` member entirely (rather than supplying `""`). Both compiled
clients still measure `apple`, `PeAr`, and `apple` respectively; paired byte
equality is true while the native expectation state is `missing` and Rust is
`not_asserted`. Thus missing expectation does not stand in for an empty measured
result, and expectation assertions remain distinct from actual-vs-actual
comparison. Reproduce with `python3 -m unittest -v
verification.unit-inventory.test_paired_transforms.PairedTransformTests.test_missing_expectation_still_measures_lowercase_identity_and_mixed_case`.
Scope remains these static synthetic inputs and local clients only.

Directional-trim rows use only benign ASCII fruit labels and spaces (padded,
one-sided, empty and plain). `trimLeft`/`trimRight` preserve the opposite edge
and are dispatched to named primitives, not inferred from `trim`. The tests
retain a deliberately bad expectation and an unavailable producer sibling
separately from actual output. No inventory fixtures are loaded and no suite
credit is projected.

Reproduction from repository root: `python3 -m unittest -v verification.unit-inventory.test_paired_transforms verification.unit-replay.test_transformations.TransformationByteKAT.test_directional_trim_dispatch_and_negative_controls`. Native environment observed here: `pkg-config --modversion modsecurity` => `3.0.17`, `pkg-config --cflags --libs modsecurity` => `-I/usr/local/include -lmodsecurity`; native dispatch calls upstream `Transformation::instantiate("t:" + name)` and `transform`. Rust is the workspace `modsec::Transformation::{TrimLeft,TrimRight}` via `apply_transformations`. On this revision, padded input hex `2020706561722020` produced left `706561722020` and right `202070656172` on both; single-edge, empty, and plain cases also matched their named expected values. Negative controls assert opposite-edge retention and an unsupported sibling stays unavailable/unsupported. These are local synthetic measurements only.

Run only this dedicated synthetic test from the repository root:

```sh
cd verification/unit-inventory
python3 -m unittest -v test_paired_transforms
```

The native test module is imported only as a library; its runner's `main` is
guarded. This exercise does not run the reference CLI, inventory scripts, or
official fixtures. The fixed KATs demonstrate transport, expectation, and byte
comparison bookkeeping only. They are not a compatibility claim, broader
transformation coverage, or security test.

The fixed operation set is `lowercase`, `none`, `trim`, and `length`, over
synthetic fruit text only. `paired_report()` returns the in-memory report;
`write_report(PATH)` writes it only to an explicitly selected path. No report
is written by default. This remains a narrow producer KAT, not corpus coverage.

The replay-to-report composition KAT also supplies its locally authored inert
fixture as `trusted_source_bytes` to `replay_entry`; that narrowly scoped option
hashes those exact in-memory bytes without opening a path. The fixture digest is
independently declared in discovery and the stream, while source, ordinal, and
case identity are separately matched by the report. The adapter is an in-memory
lowercase feeder, not a child process. The positive case contains an authenticated Rust replay measurement; the native
sibling is absent and the paired comparison remains unavailable. The detached-digest
negative case retains Rust producer attribution while its per-case observations are
unavailable; no native measurement is supplied or inferred. This is a synthetic tool KAT,
not a compatibility or suite claim.
# Source-occurrence binding

`replay_bound_entry(source_bytes, source_identity, ordinal, declared_case, feeder)` checks the supplied JSON bytes at the exact zero-based position using JSON type-preserving structural equality before calling the existing replay path. Repeated equal cases remain distinct positions. This establishes caller association only; bytes and identity are caller supplied, not authenticated. The older `replay_entry` and digest-only behavior remain available and do not themselves bind a declared case to an ordinal.

## Source-bound Rust producer integration (T-2081)

The synthetic paired path now passes its hand-authored, in-memory JSON bytes and each exact occurrence through `replay_bound_entry` before invoking the existing Rust unit-replay adapter. The report therefore uses the Rust producer's byte observation at the bound ordinal, rather than an in-memory transform mock or detached filesystem snapshot. This establishes caller-side association only: it does not authenticate source provenance or establish native/ModSecurity parity. Existing fixed fruit inputs and adapter limitations remain; unsupported and unavailable observations are not promoted to passes.
