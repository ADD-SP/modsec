# VERIF-UNIT-REPLAY-SNAPSHOT-CALLER — dispatched producer KAT omitted required evidence

- **Category/status:** verification fault; caller corrected locally, independent confirmation open.
- **Affected scope:** `verification/unit-replay/test_transformations.py`,
  `TransformationByteKAT.test_dispatched_operator_producer_fruit_byte_kat` only.
- **Found on:** integrated checkout `ca1334980943dade966b8539663145305a1facf1` (parent of this fix).
- **Issue context:** reported by #762; no production engine code is involved.
- **Original reproduction:**
  `python3 -m unittest verification.unit-replay.test_transformations.TransformationByteKAT.test_dispatched_operator_producer_fruit_byte_kat`
  exited 1 with `argparse` `SystemExit: 2`, reporting required `--source-snapshot`.
- **Root cause and contract:** `replay.main` intentionally requires the explicit source
  snapshot, which binds inventory source identity and zero-based position to SHA-256 checked
  supplied bytes and the exact source case. Test caller omitted the required argument and had
  only placeholder bytes, so it did not meet the consumer contract.
- **Correction:** the existing synthetic six-case ordinary fruit KAT now supplies serialized
  source bytes and their digest/base64 snapshot, uses the constrained `operators/` source ID and
  zero-based positions, and asserts each output's source digest along with all prior byte/result
  identities and positive assertions. Wrong-digest and absent-source controls assert terminal
  unavailable rows with no observation.
- **Corrected evidence:** the command above passes (six observed/pass rows; both negative
  controls produce zero observations). Full command
  `python3 -m unittest discover -s verification/unit-replay -p 'test_*.py'` passed; its complete
  captured output was `/tmp/t1430-tests.out` in the author workspace. `git diff --check` and
  `python3 -m py_compile verification/unit-replay/test_transformations.py` passed.
- **Impact assessment:** only this verification caller failed on the supplied integrated
  revision. Production replay snapshot validation and engine behavior were not changed. Prior
  evidence from this KAT on this revision was absent/invalid because the test terminated before
  replay; the repaired assertions now verify the intended caller contract. No corpus or live
  traffic was used.
- **Reproduction after correction:** same targeted command above; broader scope is the full
  unittest discovery command above.
