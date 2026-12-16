# Bounded original string UNIT admission

`admit_string_units.py` admits only the complete installed v3.0.17 files `beginsWith.json`, `streq.json`, `strmatch.json`, `within.json`, and `unconditionalMatch.json` (28 zero-based positions). It verifies the Appendix A release archive SHA-256, compares each installed byte sequence with the corresponding member inside that archive, and passively preflights every case before invoking either producer. Only the exact operator record shape, the matching name, `type: op`, integer expectation 0/1, and ASCII letters/digits/spaces in input and operand are eligible. Any mismatch rejects the whole batch, retains a reason, returns no results, and does not print source content. No paths are caller-selected.

Once admitted, the existing `fruit_operator_batch.measure(snapshots)` runs the real local v3.0.17 C++17 operator producer and the project Rust primitive adapter over those bytes. This is an ordinary text conformance sample only: no actions, regex patterns, side effects, external dependencies, traffic, or command hooks. Each row carries original relative path, source SHA-256, zero-based position, original expected value, raw producer observations, producer assertions and actual compatibility outcomes. Unsupported/missing observations remain explicit; synthetic fruit fixtures elsewhere are not relabeled as originals.

## Reproduction and limits

Environment: Appendix A `/opt/modsecurity-3.0.17`, release archive SHA above, the local C++17 reference build used by `run_reference.py`, and Rust toolchain/dependencies pinned by repository `Cargo.lock`. Run only:

```sh
python3 -m unittest verification/unit-inventory/test_admit_string_units.py
```

The positive test executes both actual producer paths; the negative test establishes fail-closed identity handling. This does not run the broader unit inventory, official suite, security scenarios, or establish general operator compatibility. The record is limited to these 28 eligible positions. No coverage claim is made for rejected records or other corpus files.
