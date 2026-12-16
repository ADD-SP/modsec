# Bounded original string UNIT admission

`admit_string_units.py` admits only the complete installed v3.0.17 files `beginsWith.json`, `streq.json`, `strmatch.json`, `within.json`, and `unconditionalMatch.json` (28 zero-based positions). It verifies the Appendix A release archive SHA-256, compares each installed byte sequence with the corresponding member inside that archive, and passively preflights every case before invoking either producer. Only the exact operator record shape, the matching name, `type: op`, integer expectation 0/1, and ASCII letters/digits/spaces in input and operand are eligible. Any mismatch rejects the whole batch, retains a reason, returns no results, and does not print source content. No paths are caller-selected.

The fixed admission invokes the shared extractor at the actual operator source root, filtered to precisely those five relative paths. Discovery therefore records the original source root, release archive digest, per-file full-file digest and original zero-based ordinals. The shared `fruit_operator_batch.measure()` runs both actual local producers over exactly these discovered bindings. The declared ledger distinguishes discovery disposition, observation/pair disposition, and expectation availability; the 28 compared pairs do not conceal any missing siblings. Original historical evidence is retained unchanged in `evidence/original-string-units/paired-results.json`; see `evidence/original-string-units/corrected-results.json` for corrected output. The original scope fault is recorded in `verification/gaps/VERIF-UNIT-DISCOVERY-IDENTITY-001.md`.

This is an ordinary text sample only: no actions, regex patterns, side effects, external dependencies, traffic, or command hooks. Unsupported/missing observations remain explicit; synthetic fruit fixtures elsewhere are not relabeled as originals. The corrected evidence is not independent integration evidence and earns no official credit.

## Reproduction and limits

Environment: Appendix A `/opt/modsecurity-3.0.17`, release archive SHA above, the local C++17 reference build used by `run_reference.py`, and Rust toolchain/dependencies pinned by repository `Cargo.lock`. Run only:

```sh
python3 -m unittest verification/unit-inventory/test_admit_string_units.py
```

The positive test executes both actual producer paths; the negative test establishes fail-closed identity handling. This does not run the broader unit inventory, official suite, security scenarios, or establish general operator compatibility. The record is limited to these 28 eligible positions. No coverage claim is made for rejected records or other corpus files.
