# T-2631: standalone rule execution debug trace

Status: bounded first-phase implementation and regression. Scope is memory-only host debug observations for one ordinary standalone `SecAction` and subsequent `TX.fruit` readback. No file logging, arbitrary data, matching/projection/operator changes, or external requests.

## Exact shared rules and execution

```apache
SecRuleEngine On
SecAction "id:732010,phase:1,pass,log,setvar:TX.fruit=pear"
SecRule TX:fruit "@streq pear" "id:732011,phase:1,pass,nolog"
SecRule TX:fruit "@streq pear" "id:732012,phase:2,pass,nolog"
```

One synthetic `GET /fruit/pear` transaction, ordinary well-formed Host header in native client; execute request headers then request body. Both readbacks are `pear` and both rules match. Request body processing is phase 2; response-header processing would not run phase 2 (initial failed test used the wrong callback and was corrected).

## Pristine native memory sink

Source: unmodified installed libmodsecurity 3.0.17 (`pkg-config --modversion modsecurity` = `3.0.17`, `/usr/local`, linked with `-lmodsecurity`). The sink is a subclass of released `modsecurity::debug_log::DebugLog`; level 9, writes collected only in process memory. C++ source: `native.cpp`; reproduce with:

```sh
g++ -std=c++17 verification/gaps/T2631-standalone-debug/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2631-native
/tmp/t2631-native
```

Native configuration includes `SecDebugLogLevel 9` to enable native debug events. The raw sink output was normalized only by replacing timestamp/transaction token with `[TX]`; complete normalized output is `native.normalized.out`. Significant sequence: phase REQUEST_HEADERS; `(Rule: 732010) Executing unconditional rule...`; `Saving variable: TX:fruit with value: pear`; rule 732011 executes `StrEq pear` against `TX:fruit`, `Rule returned 1`; phase REQUEST_BODY; rule 732012 likewise sees `pear` and returns 1. This confirms the native standalone entry event and phase association, not a fabricated matched result. Adjacent ordinary rules are independently observable through `Rule returned 1`.

## Rust memory sink

Permanent exact-sequence regression: `host_debug::standalone_action_has_execution_entry_diagnostic_and_later_readback` in `crates/modsec/tests/phase_diagnostics/host_debug.rs`. It checks the seven events in order: phase 1 start, unconditional action execution start (rule 732010), phase 1 readback matched (732011), phase 1 finish, phase 2 start, phase 2 readback matched (732012), phase 2 finish; every event carries the same transaction ID. Rust uses `DebugObservationLevel::Execution`; no filesystem path is configured. Native levels 4/9 represent native verbosity; the Rust event stream is a separate structured host diagnostic API, not a byte-for-byte native debug transcript.

Native log action delivery (`log`) is separate from this debug trace, and `nolog` readback rules still produce debug rule outcomes. Threshold/quiet and callback controls remain covered by existing `host_debug` tests; this increment does not change those controls.
