# T2112 supplied-observation design evidence

Scratch-only participating design, based exactly on
`5105a7b1eca9fca2ecb1c28ca9d14211ce268ead`; no commit or publication.

Verification-tool defect: selected observed ID was dropped by `stage_record`;
optional supplied native label observations were dropped by `adapt_native_batch`.
A null/malformed present field could advertise `availability=measured` despite
an invalid disposition. The GET parser also replaced observed count with zero.

Source contracts inspected read-only: `RuleMessage.rule_id` is present in
`crates/modsec/src/lib.rs`; the named Rust client selects one record and emits
its ID, while the named native client emits the first record's observed ID.
Neither named protocol emits a complete message ledger. The native batch
adapter previously intentionally omitted labels; this design does not assert
that its producer emits them. It passes through explicitly supplied optional
records and otherwise keeps absence. No engine or native changes proposed.

Known answers: full ordinary stage report plus existing summary code, both sides
explicitly supplied synthetic fruit records; equal observations; only rule ID
changed; empty/null/malformed channels; repeat/order changes; GET unavailable vs
measured empty; preserved sibling comparisons; unavailable channels reduce field
coverage only; valid different fields remain counted. Legacy parsed synthetic
output still cannot attest complete ledgers. Existing direct and mapping tests
retained. No assertion weakening or UNIT strict adapter changes.

Checks: `PYTHONPATH=verification/reference-regression python3 -m unittest
verification.reference-regression.ordinary-labels.test_named_pair` (15 tests).
Synthetic-only combined loader runs that module and `test_stage_projection`,
excluding exactly `test_real_locked_rust_batch_projects_typed_phase_action`
because it launches the engine, prohibited by this assignment. No Rust build,
Clippy, rustfmt, native process, suite, policy, scenario, traffic or credential
work. Python patch whitespace checked with `git diff --check`.

Remaining: independent review, integration by author, and normal applicable
admission checks. This is tool-design self-test evidence, not compatibility or
suite credit. The inventory-report runtime-attestation path was not bypassed or
claimed covered; tests exercise the actual ordinary report and summary path.

Final scratch results: 15 named-pair tests passed; 53 combined synthetic tests
passed (15 named-pair + 38 projection; exactly one engine-launch test excluded).
`python3 -m py_compile` on the four modified Python files passed; `git diff
--check` passed. All results concern this uncommitted design patch against the
exact base above. Build/Clippy/Rust formatting not applicable (no Rust edits).

Reproduce the synthetic-only combined check from the patched repository:

```python
import unittest
suite = unittest.TestSuite()
for name in ('verification.reference-regression.ordinary-labels.test_named_pair',
             'verification.reference-regression.test_stage_projection'):
    for group in unittest.defaultTestLoader.loadTestsFromName(name):
        for test in group:
            if test._testMethodName != 'test_real_locked_rust_batch_projects_typed_phase_action':
                suite.addTest(test)
result = unittest.TextTestRunner(verbosity=2).run(suite)
raise SystemExit(not result.wasSuccessful())
```

Run with `PYTHONPATH=verification/reference-regression python3` on standard input.
