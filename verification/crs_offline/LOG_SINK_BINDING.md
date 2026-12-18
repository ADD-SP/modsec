# Original CRS assertions and explicit local log sinks

This bounded bridge binds the **unchanged original predicates**, not a new test
profile, to paired public observations and actual local sink files. It reuses
`original_predicates.score`: full source identity, exact rebound inputs, source
snapshots, producer completion, complete ordered phases and transaction-local
raw callback associations must validate before any sink assertion is scored.
Missing or malformed sinks cannot fall back to callback-only scoring.

## Facts, assumptions and withheld assertions

Observed: complete public callback records, their transaction/rule identities,
the local sink's measured bytes, and unique chronological marker boundaries.
The window reader ports installed pristine `CRS_Tests.py`
`FooLogChecker.get_logs`: exclude both markers and return intervening UTF-8
lines newest first. Tests independently run only the pinned original
`BackwardsReader` and `get_logs` definitions on local files, including a window
larger than its 4096-byte block. No original imports, hooks, pytest fixtures,
Docker, marker traffic, HTTP server or targets are executed. The strict binder
additionally rejects missing/duplicate/reordered markers rather than scanning
unboundedly to EOF. The installed file's SHA-256 is checked before use.

Required **local connector contract**: write each public callback's original
bytes once without decoration, synchronously between unique local marker lines,
then flush. The known-answer runner actually performs these file operations;
it does not claim the existing engine clients themselves wrote error.log.
The complete measured window must equal the complete associated callback byte
sequence. Rule IDs come from those associated public records, not an invented
text parser, retained snapshots, expectations or intervention status.

Only already-supported singleton-positive and negative ID predicates receive
conditional local-sink outcomes. Unsupported predicates remain held, including
multi-positive AND/OR, regex and HTTP status. No original expectation changes.
**Zero official harness passes and no full compatibility claim.** The installed
legacy script imports unavailable `ftw`; the current workflow instead selects
go-ftw 2.3.0. The legacy window source does not establish current go-ftw matcher
semantics, upstream marker traffic, nginx log decoration or HTTP host behavior.
T-2889 separately audits host authority/defaults. Source-absent host values in
the existing bindings are explicit experiment inputs, never upstream defaults.

## Reproduce offline

Use Python 3.13+ and the existing locked ruamel.yaml 0.18.6 wheel (SHA-256
`57b53ba33def16c4f3d807c0ccbc00f8a6081827e81ba2491691b76882d0c636`).
No new dependency or Rust source change is introduced.

```sh
python -m unittest discover -s verification/crs_offline -p test_log_sink_binding.py -v
CARGO_NET_OFFLINE=true cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution
c++ -std=c++17 -Wall -Wextra -Werror verification/crs_offline/explicit_native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/native-explicit
python verification/crs_offline/run_log_sink_kat.py --ordinary-local-only \
  --rust target/debug/modsec-explicit-execution --native /tmp/native-explicit \
  --output /tmp/crs-sink-observations
python verification/crs_offline/log_sink_binding.py \
  /tmp/crs-sink-observations/source.yaml /tmp/crs-sink-observations/bindings.json \
  /tmp/crs-sink-observations/execution/report.json /tmp/crs-sink-observations/sinks.json \
  --source-path REQUEST-911-METHOD-ENFORCEMENT/911100.yaml > /tmp/rescored.json
```

The runner uses the existing complete original OPTIONS/HEAD local bindings and
existing complete CRS load graph, not payload cases or a newly invented rule
profile. All other original stages remain present and held. Preserve the entire
output directory (source, bindings, mapping, exact MEX1 inputs, versions/config,
raw paired output, sink files, sink receipts and scores). The local marker
association contract is deliberately not promoted into official execution.
See `../gaps/CRS-ORIGINAL-PREDICATES-001.md`; this work does not close that gap.
