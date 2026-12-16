# T-1842: Operator measurement and expectation separation

Status: addressed in scoped verification KAT; independent review pending. Category: verification fault.

## Reproduction and evidence

`python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py` exercises temporary synthetic `streq` declarations through the existing discovery binder, Rust component response adapter (with inert canned protocol bytes), outcome projector and paired reporting API. Positive and negative returns remain measured; absent and non-integer `ret` expectations remain explicitly unassertable. Assertions are unavailable and never pass for these cases. This KAT does not execute either producer process or the engine and does not claim upstream behavior compatibility.

Evidence limits: canned results establish adapter/projection/report handling only, not operator implementation correctness, native producer behavior, process framing, or upstream test coverage. No suite credit is claimed. Further KATs should mutation-test inconsistent category/attestation metadata and exercise real process decoding only within the authorized isolated fixture boundary.
