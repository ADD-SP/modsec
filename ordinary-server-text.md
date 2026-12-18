# Ordinary server message text

`Transaction::ordinary_server_log_text()` renders actual retained ordinary
server deliveries as newline-delimited v3.0.17 text-callback records. It does
not read expected predicates, re-run rules, or infer missing match facts from
rule text. It preserves source, line, ID, metadata, byte message/logdata/tags,
match explanation/reference, hostname, decoded query-free URI and transaction
association. Its unique ID is the real Rust observer transaction ID; reference
random IDs must be normalized bijectively per transaction, not merged globally.
Use a source-aware loader to supply the real declaration label.

The bounded supported scope is standalone SecAction (genuinely empty match),
untransformed positive method streq/unconditionalMatch, and the query contains
forms with `ArgumentSubstringMatch` provenance. Other match explanations,
missing source/association facts, and disruptive/intervention records return
`ServerLogTextError` for the **whole stream**, never a partial success. Runtime
errors, body-parser diagnostics, arbitrary regex/chain references and complete
error-log semantics are not implemented by this API. The caller must not turn
an error into an empty log. The REG client publishes no server stream after an
incomplete transaction, and records the actual unavailability separately.

The public renderer shares retained-detail formatting with native audit H;
audit selection, destinations and configured writers are unchanged. The method
unconditional explanation also improves native H's formerly absent explanation.
No dependencies or lockfile entries change. All new code is safe Rust; existing
operator FFI contracts and call conditions are unchanged. Independent §6.4
assessment must still confirm the direct/indirect object scope.

## Reproduce the screened original subset

```sh
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked
CARGO_NET_OFFLINE=true python3 verification/modsecurity-regression/paired.py \
 /opt/modsecurity-3.0.17/test/test-cases/regression --ordinary-server-logs \
 --rust target/debug/modsec-reference-regression-replay --output /tmp/reg-server
CARGO_NET_OFFLINE=true cargo test -p modsec --test message_logging server_text --locked
CARGO_NET_OFFLINE=true python3 -m unittest discover \
 -s verification/modsecurity-regression -p test_full_inventory.py -k ordinary_server
```

Output must not already exist. The selection contains only the five original
`misc-escaped-quote-after-macro-expansion.json` cases and the no-match
`variable-REQUEST_METHOD.json#1`. They have been screened for local ordinary
method/message behavior: no uploads, credentials, hooks, persistence, external
resources or network transactions. Original bytes and expectations are unchanged.
All other original inventory IDs remain explicitly held. Full-mode runs use
separate disposable socket-denied roots and the pristine installed v3.0.17 API.
The existing adapter retains raw frames, logs, commands, version/hashes and
immutable originals. Rust now loads the existing debug prelude and original
rules as separate labeled source units, preserving original file/line fields.

Known-answer controls compare entire real ordinary streams after normalizing
only the transaction ID, including method streq/unconditionalMatch, SecAction
and query contains. Absent predicates must fail on both engines. Unsupported
regex and disruption must remain held, not pass on a partial Rust stream.
Passing original predicates is not full logging compatibility or §2.2 completion.
Gap `REG-ORDINARY-SERVER-TEXT-001` remains open pending independent verification
and remaining operator/runtime/intervention coverage.

### Measured author result

Evidence: `verification/modsecurity-regression/evidence/T2895/`. Five original
nonempty error predicates pass on both engines. The sixth case has empty ordinary
streams on both but its **original debug predicate fails on Rust**; the command
therefore intentionally exits 1. This failure is preserved, not suppressed, and
belongs to open `REG-DEBUG-OBSERVABLE-COVERAGE-003`. It is not an ordinary-server
rendering success for the whole test. All broader comparisons remain partial.

## Main #1418 integration
Current checks and original results: [English report](verification/modsecurity-regression/evidence/T2895/main1418/README.md). No gap closure or full equivalence claim.

## Current main 8dc3adb integration
Both server and terminal revision regressions are retained; [checks and limits](verification/modsecurity-regression/evidence/T2895/main1417/README.md). No gap closure.
