# T-1842: Operator measurement and expectation separation

Status: addressed in scoped verification KAT; independent review pending. Category: verification fault.

## Reproduction and evidence

`python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py` exercises temporary synthetic `streq` declarations through the existing discovery binder, Rust component response adapter (with inert canned protocol bytes), outcome projector and paired reporting API. Positive and negative returns remain measured; absent and non-integer `ret` expectations remain explicitly unassertable. Assertions are unavailable and never pass for these cases. This KAT does not execute either producer process or the engine and does not claim upstream behavior compatibility.

The same test mutates the Rust row's source digest after adaptation, then passes both streams through the actual paired reporter. The projector marks that row unreliable, the pair is unavailable (not compared), and paired-case accounting stays zero. Thus this metadata mutation cannot create a passing paired assertion.

Evidence limits: canned results establish adapter/projection/report handling only, not operator implementation correctness, native producer behavior, process framing, or upstream test coverage. No suite credit is claimed. This single source-digest mutation does not establish rejection of every forged category/attestation or error classification, nor does it exercise real process decoding.
