# Native reference-value runner

This adapter calls the installed, unmodified ModSecurity 3.0.17 library directly;
it does not call this repository's Rust implementation and accepts no expected
value field. Each TSV input row has four hex-encoded byte fields (`kind`,
`name`, `argument`, `value`), preserving control bytes and empty fields.
Output is the library's computed
match verdict and, for transformations, mutated value. The operator value is
also emitted unchanged to make the observed input explicit. Output values are
hex-encoded.

Run `python3 verification/unit-inventory/run_reference.py` for build plus
known-answer smoke checks (`lowercase(HeLLo) = hello`; contains(ell, Hello)
matches), plus a control-byte round trip. The expected values are only assertions in the test driver; they are
never substituted for runner output.

The original official unit harness remains the authority for its assertions:
from `/opt/modsecurity-3.0.17`, run `make check` (the upstream registered
unit suite). Its verdict is distinct from the native runner's actual-value
output and this smoke test's known-answer verdict. To inspect fixture membership
and harness coverage, run `python3 verification/unit-inventory/extract.py`.

The replay driver compares operator `ret` with the actual match boolean and
transformation `output` with actual transformed bytes, as in upstream
`test/unit/unit.cc`. Scope limit: direct calls currently pass a null transaction
and do not create the official harness transaction/context. Transaction-dependent
operators, captures and transaction-sensitive transformations are not faithfully
replayed and must be classified unsupported before treating results as
compatibility evidence. Run only with local
synthetic inputs; it sends no network traffic. It is test-only and does not
alter or instrument the reference installation.
