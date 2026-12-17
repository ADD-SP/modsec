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


## T-2504: request-body phase entry (bounded follow-up)

- Category: missing functionality; parent gap remains partial/open.
- Found at: `a5083b7ec9ba5b1d529ffb7740d8057956d6d4c7`.
- Public evidence: PR #1199 post-merge reports distinguish ordinary debug
  records from warning callbacks and retained messages. Existing
  `DEBUG-PHASE2-ORDINARY-001-source/labels.native.diagnostics` records level-4
  `Starting phase REQUEST_BODY. (SecRules 2)` before rule execution for each
  transaction. It is absent from the Rust host debug stream at the found SHA.
- Root cause: `process_request_body_inner` emits a phase observer boundary,
  but previously generated no ordinary debug entry diagnostic. A phase
  observer, retained message, or warning callback is not a debug substitute.
- Fix: use the existing safe level-4 debug dispatch/sink to emit
  `phase_started:2` before request-body processing. Keep thresholds, borrowed
  inputs, public signatures, existing assertions and evaluation unchanged.
- Regression: `message_logging::host_debug` tests phase-one/two pass/log GET
  pear rules, ordering before rule outcomes, empty bodies, Off/Execution/Audit,
  repeated calls without repeated evaluation, fresh transaction association,
  no recipient, and callback unwind containment. Existing error/configuration
  regressions remain unchanged. No additional linked test binary.

### Reference evidence and limits

Installed `pkg-config --modversion modsecurity`: `3.0.17`. Archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Released source `/opt/modsecurity-3.0.17/src/transaction.cc`,
`Transaction::processRequestBody`, line 675, emits
`ms_dbg(4, "Starting phase REQUEST_BODY. (SecRules 2)")` at API entry before
any body checks. Thus entry does not depend on a rule match, a body, or previous
phase-two evaluation. Threshold filtering remains in `src/debug_log/debug_log.cc`.
This supports repeat-entry semantics by source inspection, not a new repeated
native runtime experiment.

A fresh local execution reused the proven public client
`verification/ordinary-host-observation/native.cpp`. Scratch substitutions
changed only the config path to `/tmp/T2504-evidence/fruit.conf`, the URI to
`/fruit/pear`, and the method list to three plain GET requests. No native
interface, ownership/lifetime, callback or processing logic was changed.
The config uses `SecRuleEngine On`, `SecAuditEngine Off`, `SecDebugLogLevel`
0/4/5 and isolated debug files, with these ordinary rules:

```apache
SecRule REQUEST_METHOD "@streq GET" "id:250401,phase:1,pass,log,msg:'pear'"
SecRule REQUEST_METHOD "@streq GET" "id:250402,phase:2,pass,log,msg:'pear'"
```

Build: `g++ -std=c++17 -Wall -Wextra -Werror /tmp/T2504-evidence/native.cpp -o /tmp/T2504-evidence/native $(pkg-config --cflags --libs modsecurity)`.
Run per level: `LD_LIBRARY_PATH=/usr/local/lib /tmp/T2504-evidence/native`.
The raw local build/runtime/debug outputs remain only in private disposable
`/tmp/T2504-evidence/`, not Git or an artifact, as required by assignment.
For each level, all three phase-two returns were 1. Level zero emitted no
entry records; levels four and five each emitted three level-4 REQUEST_BODY
entries, each immediately before rule 250402 execution. Only debug-file
records were used as debug evidence; callback/retained outputs were not.
No failed adapter was investigated or used, no instrumentation, official
cases, external traffic, policy/detector testing, or new native wrapper.

Only this entry event is added. Native wording, operator/action diagnostics,
other omitted phases/levels, full-stream ordering and complete debug parity
remain outside scope. Rust has a different string projection; normalization
maps the native REQUEST_BODY entry to `phase_started:2` and ignores timestamp/
random ID values, not per-transaction attribution or relative event order.
No dependency or FFI/unsafe change. Direct/indirect §6.4 inventory is empty:
this safe pre-processing diagnostic changes no native wrapper arguments,
contracts, resource lifetimes, generic bounds, or invariants. Independent
review and integration confirmation are pending; this entry does not close
the parent gap.
