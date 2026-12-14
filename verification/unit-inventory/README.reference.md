# Native reference-value runner

This adapter calls the installed, unmodified ModSecurity 3.0.17 library directly;
it does not call this repository's Rust implementation and accepts no expected
value field. Each TSV input row is `tfn<TAB>name<TAB>argument<TAB>value` or
`op<TAB>name<TAB>argument<TAB>value`. Output is the library's computed
match verdict and, for transformations, mutated value. The operator value is
also emitted unchanged to make the observed input explicit. Tabs/newlines in
fields are outside this initial adapter's supported format.

Run `python3 verification/unit-inventory/run_reference.py` for build plus
known-answer smoke checks (`lowercase(HeLLo) = hello`; contains(ell, Hello)
matches). The expected values are only assertions in the test driver; they are
never substituted for runner output.

The original official unit harness remains the authority for its assertions:
from `/opt/modsecurity-3.0.17`, run `make check` (the upstream registered
unit suite). Its verdict is distinct from the native runner's actual-value
output and this smoke test's known-answer verdict. To inspect fixture membership
and harness coverage, run `python3 verification/unit-inventory/extract.py`.

Scope limit: this first adapter supports direct operator/transformation API
calls, not full rule loading, transaction variables, operator captures, or
operators requiring initialized transaction state. Run only with local
synthetic inputs; it sends no network traffic. It is test-only and does not
alter or instrument the reference installation.
