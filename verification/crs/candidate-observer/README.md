# Candidate observer

This narrow observer executes only locally supplied v1 JSON records with one trusted, fixed SecLang source. It is not a comparator, CRS runner, or readiness certificate. Inputs whose rule source differs, whose envelope is unsupported, or whose types/byte values are invalid fail closed. Engine load errors are reported as `rejected`; envelope and unsupported cases are `unsupported`. The transaction output derives `stage_id` as `<scenario id>#<index>:derived`; it is not a manifest identity match. Engine stages and public server logs are returned. Audit messages are pending because the current slice does not render audit output. Status reflects supplied host response status. State is isolated per scenario; transactions share one compiled engine but use independent transaction states.

Preflight requires a nonempty string `id`, rejects unknown envelope/transaction keys, and rejects any `wait_ms` other than zero before running any transaction in that scenario. Inputs accept only version `1.1` and protocol scheme `http`; the engine request protocol is `1.1`, while response protocol is supplied as `HTTP/1.1`. Connection and Uri stages are included. Log message/data have both UTF-8-lossy display values and exact byte arrays. These are projected observations only; protocol behavior has not been independently established against host expectations.

Build against the supplied engine source tree (must have Cargo.lock):

```sh
verification/crs/candidate-observer/build.sh /path/to/engine /tmp/candidate-observer
/tmp/candidate-observer /path/to/trusted-rules.conf < synthetic.jsonl
```

Run the executable synthetic JSONL CLI selftest (builds once and feeds three
rows through one stdin pipe):

```sh
verification/crs/candidate-observer/selftest.sh /path/to/engine
```

This is a standalone adapter source tree rather than a checked-in Cargo package. `build.sh` creates a temporary Cargo workspace, copies this source and the supplied engine's checked-in `Cargo.lock`, and appends only the local adapter package entry. The generated manifest depends on the supplied engine's `modsec` crate and `serde_json = 1.0.28`; therefore the engine lockfile must already include that exact serde_json version and its resolved dependencies. No parent CRS build, registry access, or production source/lockfile modification is performed. The absolute engine path is encoded for TOML, including spaces and quotes. All Cargo commands use `--locked` and an explicit temporary target directory, independent of `CARGO_TARGET_DIR`; the temporary workspace is removed on exit. The requested executable path is preserved, including spaces.

Build performs locked Cargo build, tests, all-target Clippy with `-D warnings`, and nightly rustfmt check. The smoke test is synthetic and local only.

It asserts valid/malformed/valid row accounting, identities, derived stage IDs,
JSON syntax-error metadata, no transactions for malformed input, and fresh
scenario isolation. This is a synthetic smoke test only.

The build runs `cargo build --locked` for both source trees and uses `rustc --extern modsec` from the source-built engine. Rule files must be trusted, ordinary inert local rules without includes. This implementation supports simple requests and request/response header/body/logging lifecycle only. It does not establish engine/adapter equivalence, FTW stage identity, audit parity, or support for arbitrary rules. No corpus is run.
# Batch observer result accounting

The executable emits exactly one JSON result for each stdin JSONL row, including malformed JSON rows (`id: null`, `input_line`, and `not_processed`). Valid rows retain their supplied scenario `id`; outputs contain ordered transaction observations with count, ordinal, and `stage_id` derived from scenario ID plus zero-based transaction index. The transport has no input `stage_id`, so this is explicitly derived correlation, not identity proof. Preflight failure suppresses all transaction observations (no partial input is processed). The `load.status` distinguishes accepted trusted source, typed parser rejection (`rejected` with raw engine diagnostic), and unsupported/preflight outcome. Engine execution errors are reported as not-completed, never as assertion failures.

Each status is the input response status, not a host-generated future response status. The observer takes intervention immediately after each processed phase, stops subsequent phases after disruptive intervention, and does not claim logging was processed in that case. A phase error after successful compilation keeps `load.status: accepted`, all earlier transaction/stage observations, and marks the failing stage and remaining stages/transactions as failed or not executed. It includes the engine error kind, context frames, raw display detail, phase, and transaction ordinal. Audit observations remain pending/unsupported. Synthetic tests cover a phase-1 denial and a non-disruptive control; they are implementation smoke tests only.

Build implementation: `build.sh` generates a temporary Cargo workspace from
this source and the supplied engine's `Cargo.lock`, adding only the local
adapter package stanza. It requires that lockfile already resolve `serde_json`
1.0.28. Cargo build/test/Clippy use `--locked`; no parent CRS build or registry
access is performed. Engine paths are TOML-escaped and build output lives in a
fresh explicit target directory, independent of `CARGO_TARGET_DIR`. The output
path and temporary directory may contain spaces. Nightly rustfmt is checked.
