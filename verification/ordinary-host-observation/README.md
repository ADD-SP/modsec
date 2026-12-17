# Ordinary host observation

This reusable public-API example demonstrates existing host warning delivery without
changing the engine. Run from a clean checkout with the supplied v3.0.17 installation:

```sh
verification/ordinary-host-observation/run.sh /tmp/fruit-observation
cargo test -p modsec --test message_logging --locked ordinary_host_observation
```

The script compiles the native client with `g++ -std=c++17 -Wall -Wextra -Werror`
and `pkg-config --cflags --libs modsecurity`, then runs the Rust example using locked
dependencies. It writes raw output outside the checkout. It sends no network traffic;
connection addresses are in-memory API parameters. Both clients load `fruit.conf`
unchanged once and reuse it for independent GET, POST, GET transactions at `/apple`.

## Public observation path and result

Native: register `setServerLogCb` with `RuleMessageLogProperty` and copy the borrowed
message during the callback. Compare it independently with `m_rulesMessages` after
processing. `RuleMessage::getPhase()` provides the SecLang phase. Pointer equality
checks association with the current transaction. Rust: implement
`Observer::on_log_delivery`, attach with `Rules::with_phase_observer`, and copy the
transaction token, phase, rule ID and occurrence before returning. Inspect
`Transaction::messages()` alongside `message_contexts()` for phase/token attribution,
and separately inspect `retained_messages()` for native-compatible saved records.
Tokens are process-local; do not compare their numeric values across engines.
`on_message` is a retained-record observation, not a substitute for the warning sink.

For each GET both clients deliver and save IDs **248601/phase 1, 248603/phase 2,
248605/phase 5**, in that order, with message `apple`. Nolog IDs 248602, 248604,
248606 appear in neither channel. POST yields zero records and callbacks. Native
phase results are 1 and interventions absent (status field 200); Rust results are
Continue. Equal fruit labels deliberately require association by ID/phase, not text.
Raw streams are preserved under `evidence/`; no textual equality or serializer claim
is made. `Some("apple")` and `"apple"` represent the same optional message here;
transaction pointers/tokens are checked within a client, not normalized into one ID.

This is author-side bounded measurement, not independent verification or full CRS
compatibility. Audit engine is Off. Excluded: audit sinks, disruptive outcomes,
chains, phases 3/4, arbitrary flags and official corpus. No instrumentation, production
FFI/unsafe changes, dependency changes, or direct/indirect §6.4 object changes.
The native client uses only installed C++ public interfaces; it is not linked into Rust.
See [the investigation record](../gaps/HOST-ORDINARY-CALLBACK-2486.md) for §5.5 traceability.
