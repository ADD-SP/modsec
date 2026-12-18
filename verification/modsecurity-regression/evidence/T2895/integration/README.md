# Current-main conflict reconciliation

Code revision: `8e654015c713e01815473b83d0d7113058ea2110`.
Parents: original PR `6fd40189a670c7b9719a1467b22cdea27be18e5e` and
public main `72a6711b5` (including #1397/#1401). Public blocker: #1406 comment
7838407624. Neither parent's original evidence was replaced.

Resolved the six named harness conflicts by retaining both actual configured-audit
file captures and ordinary server text independently. Source-aware rule loading,
context provenance, actual-file assertion selection, both screened modes and both
bilingual guides remain. Automatic engine merges retain actual match explanations
and current-main observation changes. Coordinated concrete replay/provenance
constraints with Design peers T-2907/T-2910; no private review findings exchanged.

## Commands, scope and results

`checks.tar.gz` is artifact d35ee706-5ed9-4a5b-8287-39b6d0bff154,
SHA256 c5a0be8e323d2d1741263a9995d16d915baae816fbc42ce386015b67a50e1f35,
job job-0000000000005036. It contains separate commands/logs/status, exact revision,
versions, input/source hashes, original inputs/expectations, raw native/Rust frames,
assertions and full inventory holds for both actual reruns. Binary executables
are excluded from the archive. Inherited Cargo settings; CARGO_NET_OFFLINE=true:

| Check | Command | Result |
|---|---|---|
| Affected build | `cargo build -p modsec-reference-regression-replay --locked` | pass |
| Focused regression | `cargo test -p modsec --test message_logging --locked` | 304 pass |
| Replay tests | `cargo test -p modsec-reference-regression-replay --locked` | 11 pass |
| Tool controls | `python3 -m unittest discover -s verification/modsecurity-regression` | 69 pass, includes actual known-answer/negative/fault controls |
| Integrated regression | `cargo test --workspace --locked` | pass, includes §2.1 and doctests |
| Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| Formatting | `cargo +nightly fmt --all -- --check` | pass |

Paired repro commands are stored verbatim in `ordinary-{server,audit}.command`.
Both use pristine local v3.0.17 public APIs and unchanged screened ordinary fixtures.
Both exit **1**, not a green run: server mode has six native passes versus Rust
five passes and one existing debug failure; audit mode has eight native passes
versus Rust two passes/six existing failures (same bounded T2888 result). These
are original assertion outcomes, NOT full compatibility. Partial observable
comparisons stay held. No omitted original is credited. `summary.json` indexes
counts; full per-case evidence and remaining inventory are in the archive.

## Clean locked build

`clean-build.log` (artifact fa09b06c-cd03-454b-9add-6c098010f6c6,
SHA256 0a004bbc76ab780f076f0cb209170e8dc7f5fa8c8161d1999bbbd266fd32f944)
records a successful `CARGO_NET_OFFLINE=true cargo build -p
modsec-reference-regression-replay --locked` on this exact code in a clean=true
container, without preheat/shared sccache. rustc/cargo 1.100.1, Linux GNU. The base
image's clean registry previously lacked json-event-parser; local existing Cargo
registry cache/index was supplied offline, not downloaded and not re-resolved.
Registry supply archive SHA256:
`8f32abc2aaac032f97a3e783460163da36b77b651c5abec630da8cee7ae3852c`.
Reproduce with a clean container, copy the existing local Cargo registry cache/index
into its Cargo home, retain inherited flags, and run the locked/offline command.
The log shows every dependency compiled, including json-event-parser 0.3.0.

No new dependency/lockfile or unsafe change. Independent incremental code/safety
assessment must cover resolved replay paths and automatic engine merges on the
published head; old-head conclusions alone do not validate this integration.
All prior exclusions remain; gaps stay open; §2.2 NOT met. This report/evidence
commit changes no tested source; code checks are reused at the exact code SHA above.
