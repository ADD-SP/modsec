# Paired synthetic transformation report

`paired_transforms.py` and `test_paired_transforms.py` pair measured output from the
test-only native transformation dispatcher and Rust unit-replay transformation
adapter. The private source is written once per report invocation and contains
only a fixed marker; the three fixed `lowercase`/`none` fruit inputs are explicit
in `CASES`. Each row retains its source identity/ordinal, source and input SHA-256,
expectation state for each producer, raw expected values, actual output bytes
(hex, with the empty byte string represented as `""`), and comparison verdicts.
An output is not inferred from an expected value. A failed Rust transport retains
base64 stdout/stderr and becomes unavailable, not an assertion failure.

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
