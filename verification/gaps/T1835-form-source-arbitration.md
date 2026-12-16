# T1835-FORM-SOURCE-001

- Category: semantic difference / aggregate host readback inconsistency.
- State: fixed by PR #925; independent verification pending.
- Scope: ordinary URL-encoded form source arbitration and aggregate `ARGS` host readback.
- Discovery revision: `3855dec3b2d423edad84a7958262883d62931838` (task checkpoint).
- Input: synthetic POST request with query `fruit=pear`, raw URL-encoded form body, and explicitly supplied host form descriptors (including a separate empty descriptor case).
- Contract: supplied host form input is authoritative even when explicitly empty (`Some(&[])`); absent host input (`None`) permits raw body parsing. Query remains separately combined. The same effective selected form collection must feed phases, rule/macro consumers and host aggregate readback.
- Reproduction/regression: `cargo test -p modsec --test request_variable_rules --locked`; test `aggregate_args_readback_includes_authoritative_host_form_even_when_empty` checks keyed aggregate values for the nonempty case and absence of POST values for the empty override. Existing request-variable rule tests exercise phase consumers and per-source targeting. No assertions were weakened.
- Oracle control: `verification/gaps/T1835-form-source-control/REPORT.md`, `fixtures.tsv`, `rules.conf`, `client.cc`, `outcomes.txt`, `reproduce.sh`, and environment/source checksums. Participating designer ran unchanged installed ModSecurity v3.0.17 against common query/raw-body inputs using public C++ API. It is a control only, not native validation of host overrides. Recorded actual behavior includes phase-specific availability and reverse insertion order for keyed duplicate resolution; no claim of wire-order parity.
- Evidence limitation: the archived native control is designer evidence, not independent Rust verification. No Rust host override can be represented by that native path. Rust regression covers public readback and rule consumers, but independent confirmation remains pending.
- Reproduction command: `cargo test -p modsec --test request_variable_rules --locked`. The oracle reproduction is documented in the control report and `reproduce.sh` and requires the supplied local mission image/library.
