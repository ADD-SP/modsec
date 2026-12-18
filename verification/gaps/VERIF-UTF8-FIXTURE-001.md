# VERIF-UTF8-FIXTURE-001: UTF-8 validation fixture assertion discrepancies

- Category: verification fault / pending investigation; status: open.
- Scope: verification-only public-API replay of the five original
  `validateUtf8Encoding` cases listed below. Discovered on PR #127 at
  `c86a8b0c9cda34cff2b0b592c41d0da56178c89b`.
- Source: unchanged official fixture
  `operators/validateUtf8Encoding.json`, ordinals 27–31. The `input` values
  are literal backslash text as encoded in the source JSON, not decoded hex
  bytes: `\\0\\xe4`, `\\xe4`, `\\x03\\xbf`, `\\xc9\\x3b`, `\\xFF\\0`.
- Expected (fixture `ret`): `1` (true) for each. Observed through the current
  Rust adapter: `false` for each. Result IDs are
  `operators:operators/validateUtf8Encoding.json#27` through `#31`.
- Evidence/reproduction: `verification/unit-replay/results/operators.jsonl`
  contains the complete per-row original case, input, expectation and
  observation. Reproduce with
  `python3 verification/unit-replay/replay.py --mode batch --output /tmp/operators.jsonl`
  from the repository root. At discovery, stream and batch output were
  byte-identical, SHA-256
  `0b5632b7889a71c5d946259f5030bc0c362be261cbaa594101e4c060b2c7ef41`.
- This is a mismatch against the fixture assertion only. No v3.0.17 native
  reference comparison has been performed; do not infer an engine difference.
  Investigate whether fixture expectation semantics, source-string decoding,
  or adapter input handling explains the result. Keep the three separate
  ordinary invalid-byte-range parameter results distinct from these cases.
- Resolution: open pending evidence-backed investigation and, if applicable,
  a faithful native comparison. Do not close without provenance and disposition.

## T-2761 provenance correction (not closure)

The historical false observations above used literal backslash input text and
are superseded as decoder evidence, not established engine differences.
`test/unit/unit_test.cc::json2bin` replaces input `\\xHH` / `\\uHHHH`
after JSON/C-string construction; it does not replace `\\0` and does not decode
parameters. See `verification/unit-replay/OPERATORS.md` and its separate raw
`utf8-provenance.json` evidence for exact original zero-based ordinals 27–31,
source digest and effective bytes. No native execution or fresh UTF-8 fixture
execution is claimed by T-2761. This gap remains open; do not infer compatibility
or closure from a change to the input decoder alone. The historical command
above also predates the now-required `--source-snapshot` argument.
