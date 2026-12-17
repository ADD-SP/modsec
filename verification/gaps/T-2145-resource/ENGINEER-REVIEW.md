# T-2145 evidence disposition

The retained participating-Designer paired package (`REPORT-502cb.md`, raw
ordered observations, fixtures, client sources, build/run scripts, and public
report) measures Rust `502cb1c04aae2fb4a1b1212e846cbf0e9f781f38` against installed
unmodified ModSecurity v3.0.17. Current production checkpoint
`1e71466445a5e45dd25955edab4fe96de84546b4` has the same complete Git tree
`a12ff792c26e6a0a6fab75f1a0105b47ff7b2ebb`; the evidence applies by production
identity, not by claiming a newly measured commit or physical-file identity.

Paired observations establish ordinary unbound literal/TX writes retaining
values across rules/phases/fresh transactions; unbound RESOURCE colon/dot
expansion; empty missing RHS behavior; later binding selecting a separate
namespace; and bound controls. The original public #1039 counterexample's
physical fixture was unavailable; `public-unbound.conf` is expressly a tracked
reconstruction, not a literal replay. Raw and normalized observations preserve
load/completion and ordered messages separately.

Limitations remain visible: strict completion plus ordered message parity is
5/23; 11 ordinary cases complete but differ on the `&RESOURCE:juice` count
witness (native logs rule 954006; Rust does not). Five computed-empty variants
remain a separate MissingVariable mismatch; two direct-empty forms reject on
both. This change does not claim those behaviors match. `contrast-8fbb/` retains
the screened source-only no-op contrast package and its report; it is not
substituted for the stateful native measurement. No identity claim is made for
unavailable original physical inputs.

These finite, benign fruit-label pass/log observations are not security tests,
traffic, instrumentation, interventions, or broad conformance evidence. The
packages are participating-Designer evidence, not independent review.

## Engineering checks on production checkpoint

At `1e71466445a5e45dd25955edab4fe96de84546b4`:

- `RUSTFLAGS='-D warnings' cargo build --locked -p modsec`: passed.
- `cargo test --locked -p modsec --test resource_binding_action`: 23 passed.
- `cargo test --locked -p modsec --test phase1 three_independent_transactions`: 1 passed (97 filtered).
- `cargo clippy --locked -p modsec --all-targets -- -D warnings`: passed.
- `cargo +nightly fmt --all -- --check`: passed.

These checks are separate from and do not supersede the paired observation
limits above. No `unsafe`, FFI, or dependency changes; no §6.4 objects affected.

Evidence-only follow-up checkpoint `ce3ab6664bf8d23274f3e9de374e1cf80b026ccc`
adds these screened source/results. Its whole-repository tree naturally differs
from the measured checkpoint due to the evidence directory. The production
subtree `crates/modsec` is exactly identical to the measured checkpoint
(subtree object `6bfc065a0f380fd4628a3b678c04acce2fd41f4f`); Cargo manifests/lock
and both focused bilingual semantics docs also have identical tree entries.
