# Independent verification — audit JSON ordinary sections

Verifier: T-3008, independent of T-2883 implementation. Exact starting revision: `00b7c8e8157936cb7abd0bc8e87f732201116268` (branch `kon-swarm/75036c3e782b4ba58cb1becd09261d21/T-3008`; clean before edits). Installed `pkg-config --modversion modsecurity` reports 3.0.17. The previously recorded official archive SHA is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

## Independent paired run

Ran from the unmodified starting source with local benign fixtures only:

```sh
bash verification/audit-json-sections/run.sh /tmp/t3008-independent
```

`run.sh` sets `CARGO_NET_OFFLINE=true`; it builds Rust public API probes and C++ probes linked against `/usr/local` via pkg-config/rpath, with no native source modifications, external traffic or sensitive payloads. Results: `PASS 15 paired cases; normalization and mutation controls passed`; `PASS 6 configured pairs, transaction/phase association and Concurrent index lengths/digests`. This covers original/reduced fixtures and the recorded variants, including ordinary/repeated headers, selected parts, configured default/recommended output, and two transactions per configured pair. Comparison enforces order and association and mutation controls detect body/header/identity/order/case/duplicate loss. Per original report normalization is limited to timestamps, deployment `server_id`, and producer engine-version labels; association/order and substantive fields remain checked. Native machine-derived `server_id` is redacted in receipts by the harness.

## Permanent regressions and quality

On exact starting SHA, all passed with inherited Cargo settings and locked offline dependencies:

- `cargo test -p modsec --test audit_harness --locked --offline`: 89 passed.
- `cargo test -p modsec --lib --locked --offline`: 349 passed.
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: passed.
- `cargo +nightly fmt --all -- --check`: passed.

No changes were made to product code or original author evidence. Independent exact SHA is the source SHA above; verification documentation/gap status changes are on this PR head.

## Per-record conclusion and limits

- `AUDIT-JSON-ORDINARY-SECTIONS-001`: independently verified for described ordinary JSON B/F members, inert D/G/I/J/K selection and cited variants/regressions. No discrepancy observed.
- `AUDIT-IMPLICIT-PARTS-C-001`: independently verified that omitted directive selects ABCFHZ consistently for Native and JSON in tested fixture/configuration cases, including configured default/recommended regression. No discrepancy observed.

These are bounded fixture conclusions, not proof of full ModSecurity compatibility. Broader exclusions in the preserved T-2883 report remain exclusions. No random/final-acceptance claim is made. Commands use the present local image and are reproducible on that image; no claim of a clean-container replay in this independent turn.
