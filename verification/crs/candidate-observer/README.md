# Candidate observer

This narrow observer executes only locally supplied v1 JSON records with one trusted, fixed SecLang source. It is not a comparator, CRS runner, or readiness certificate. Inputs whose rule source differs, whose envelope is unsupported, or whose types/byte values are invalid fail closed. Engine load errors are reported as `rejected`; envelope and unsupported cases are `unsupported`. The transaction output derives `stage_id` as `<scenario id>#<index>:derived`; it is not a manifest identity match. Engine stages and public server logs are returned. Audit messages are pending because the current slice does not render audit output. Status reflects supplied host response status. State is isolated per scenario; transactions share one compiled engine but use independent transaction states.

Preflight requires a nonempty string `id`, rejects unknown envelope/transaction keys, and rejects any `wait_ms` other than zero before running any transaction in that scenario. Inputs accept only version `1.1` and protocol scheme `http`; the engine request protocol is `1.1`, while response protocol is supplied as `HTTP/1.1`. Connection and Uri stages are included. Log message/data have both UTF-8-lossy display values and exact byte arrays. These are projected observations only; protocol behavior has not been independently established against host expectations.

On a phase error after successful compilation, `load.status` remains `accepted`; earlier transaction/stage observations are retained, and the failing stage and remaining stages/transactions are marked failed or not executed. Error observations include engine kind, context frames, raw display detail, phase, and transaction ordinal. Each processed phase is followed by an intervention check; disruptive intervention stops later phases, so logging is not claimed as processed. Engine execution errors are reported as not completed, never as assertion failures. A phase-1 denial and a non-disruptive control are covered by synthetic smoke tests only.

## Build and selftest

Requirements: Rust/Cargo, Python 3 (used by the selftest), and `rustfmt +nightly`. From the repository root, build and run using a local engine workspace and trusted local rules:

```sh
verification/crs/candidate-observer/build.sh /path/to/engine /tmp/candidate-observer
/tmp/candidate-observer /path/to/trusted-rules.conf < synthetic.jsonl
verification/crs/candidate-observer/selftest.sh /path/to/engine
```

`build.sh` generates a temporary Cargo workspace from this source and the supplied engine's `Cargo.lock`, adding only the local adapter package stanza. The engine dependency is its local `modsec` package; the adapter dependency is external `serde_json = 1.0.28`, which must be the exact version resolved in that lockfile. Cargo build, test, and all-target Clippy use `--locked`; rustfmt is checked with nightly. Prepopulate the Cargo cache and set `CARGO_NET_OFFLINE=true` for offline use (`--locked` alone does not disable registry access). No parent CRS build or production source/lockfile modification is performed. Engine paths are TOML-escaped; a fresh explicit target directory is used independent of `CARGO_TARGET_DIR`, temporary files are removed on exit, and output/temp paths may contain spaces. The selftest builds once and pipes four synthetic JSONL rows (valid batch, unsupported wait, malformed JSON, valid fresh scenario) through the executable. It asserts result count, identity/accounting, derived stages, syntax-error metadata, zero malformed/unsupported transactions, server-log observations, and scenario isolation. This is a synthetic smoke test only.

Rule files must be trusted, ordinary, inert local rules without includes. This implementation supports simple requests and request/response header/body/logging lifecycle only. It does not establish engine/adapter equivalence, FTW stage identity, audit parity, or support for arbitrary rules. No corpus is run.

## Batch observer result accounting

The executable emits exactly one JSON result for each stdin JSONL row, including malformed JSON rows (`id: null`, `input_line`, and `not_processed`). Valid rows retain their supplied scenario `id`; outputs contain ordered transaction observations with count, ordinal, and `stage_id` derived from scenario ID plus zero-based transaction index. The transport has no input `stage_id`, so this is explicitly derived correlation, not identity proof. Preflight failure suppresses all transaction observations (no partial input is processed). The `load.status` distinguishes accepted trusted source, typed parser rejection (`rejected` with raw engine diagnostic), and unsupported/preflight outcome.

Each status is the input response status, not a host-generated future response status. Audit observations remain pending/unsupported. These are projected observations only, not proof of protocol equivalence.
