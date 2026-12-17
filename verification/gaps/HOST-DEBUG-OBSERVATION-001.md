# HOST-DEBUG-OBSERVATION-001 — post-load ordinary host debug configuration

- Category: missing functionality.
- Status: bounded implementation; independent review/integration confirmation pending.
- Found at: cf79ced3b9015d8bc4369a1570d68e728172d300, T-2490.
- Scope: public post-load debug threshold selection and synchronous ordinary event delivery.
- Remaining: complete native levels/events/wording are not implemented or claimed.
- Regression: `message_logging::host_debug` module (three public-API tests).

## Distinction and root cause

The original Rust ruleset exposed load-time `debug_log_level()` and
`debug_log_path()`, plus unconditional observer channels, but no host debug
threshold or debug stream recipient. File diagnostics required text directives
and a destination. Existing phase/rule observers, retained messages and the
server-log callback are not debug-level configuration substitutes.

Native released headers `headers/modsecurity/debug_log.h` expose
`getDebugLogLevel`, `setDebugLogLevel`, `setDebugLogFile`, and `write`.
`headers/modsecurity/rules_set_properties.h` publicly exposes `m_debugLog`.
`src/debug_log/debug_log.cc` sets the threshold after load and filters writes
using `level <= m_debugLevel`. No source/library instrumentation was used.

The exact original shared source is in `host-debug-observation/native.cpp`.
It loads once per threshold, then configures the public native logger and
processes an ordinary POST /fruit/apple with a pass/log apple rule. It uses one
fixed local /tmp destination, no transaction-derived destination, no external
traffic, no official fixtures. Raw outputs are alongside the probe.

Native runtime and pkg-config report 3.0.17. Archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
All three loads return 1; URI, header and logging calls return 1. Level 0
produces no debug records; level 4 produces initialization, URI/header/logging
and rule/action diagnostics; level 5 additionally produces the disabled-audit
notice. Raw logger timestamps/transaction IDs are retained. Semantic comparison
ignores their values, not transaction association. No stderr callback output
is used as debug evidence.

## Reproduction

```sh
pkg-config --modversion modsecurity
sha256sum /opt/modsecurity-v3.0.17.tar.gz
: > /tmp/T2490-native-debug.log
g++ -std=c++17 verification/gaps/host-debug-observation/native.cpp -o /tmp/T2490-native $(pkg-config --cflags --libs modsecurity)
/tmp/T2490-native > /tmp/T2490-native.out 2> /tmp/T2490-native.stderr
cat /tmp/T2490-native-debug.log
cargo test -p modsec --test message_logging --locked host_debug -- --nocapture
```

Rust public regression configures `Execution` after unchanged source load,
receives ordered boundary/rule/retention records without any file destination,
and confirms a separate unchanged clone remains disabled. It verifies borrowed
method input, Send + Sync rulesets, match/miss, level 0/4/5 boundaries, once-only
audit notice, no-recipient behavior, callback-unwind containment and existing
unsupported numeric directive rejection. Neither native nor Rust test denies
or changes configuration through rule actions.

## Design and limits

A typed host threshold is separate from loaded file metadata. A default no-op
`Observer::on_debug` receives borrowed engine metadata. Existing event generation
and file I/O stay in place; evaluator outcomes are also collected for an enabled
host recipient. Builders consume owned rulesets and preserve immutable sharing.
No dependency changes, FFI/unsafe additions, or changes to unsafe contracts,
resource lifetime, generic bounds or underlying native wrappers. Direct/indirect
§6.4 review found no affected project unsafe object: only diagnostic collection
and safe observer dispatch change; rule/request evaluation and native call
arguments are unchanged.

The native stream is broader than Rust's existing diagnostic subset. Supported
Rust events/omissions are documented in the bilingual host guide. This entry
must not be closed as full debug-log equivalence. Independent confirmation may
close the bounded missing-host-path portion while keeping broader omissions.

The Driver identifies public main abbd6b7a815a64c21fc8f2d492afd6270aaac71b as
adding #1192 whole-TX targets since the assigned fork. Swarm refresh_head confirms
that SHA; its object is not present in this workspace's separate object store
(`git diff` reports bad object). No gratuitous baseline import was made;
integration/conflict assessment remains with the Merger.
