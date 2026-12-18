# TRANSFORM-BASE64-NUL-001

- Category: semantic difference; status: OPEN (engine fix outside T-2776).
- Discovery: e0e6d8be933755fbaf9209a8788407b0466f984e, pristine v3.0.17.
- Scope: ordinary base64Decode bytes containing conversion-produced NUL.
- Original occurrence: transformations/base64Decode.json#5 (zero-based).
- Evidence: `verification/unit-replay/evidence/t2776/exceptions.json` preserves
  exact original metadata, converted bytes, both requests/results and assertions.
  Full artifact: d59c73b9-3657-4134-a5bb-ecd803217146, job-0000000000004802.
- Input hex: `5647567a64454e686332553d005647567a64454e686332553d`.
- Expected/native output: `5465737443617365`; Rust returns input unchanged.
- Root cause: native `src/utils/base64.cc` decode uses C-string length while Rust
  decodes the complete byte slice and retains invalid input. This record does
  not change production behavior or close the discrepancy.

Reproduce original (also runs KAT and malformed-request controls):

```sh
bash verification/unit-replay/reproduce_transformations.sh /tmp/transform-evidence
```

The adapter's prior five-name/ASCII execution policy hid this occurrence. The
policy is removed; permanent tool regression verifies unrestricted bytes,
including NUL/high bytes, and separate assertion-vs-compatibility judgment.
The original case is the current saved counterexample; no minimization claim.
Independent confirmation and an engine repair remain OPEN.

Related unexecuted scope: escapeSeqDecode.json#5 is HELD, because upstream
json2bin's `\\xga` sscanf conversion has no defined hexadecimal result. This is
not a base64 failure or compatible execution. Shared phpArgsNames assertion
failures are native expectation deviations (generic factory fallback), saved
separately in the same exception records. Full UNIT completion remains open.
