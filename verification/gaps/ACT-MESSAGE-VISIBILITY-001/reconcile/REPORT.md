# T-2674: ordinary empty-message reconciliation

## Scope and result

Author-side exclusion evidence, **independent confirmation pending**. At initial
checkout `dd33f44312c7eb75878142b81898e922a3695c55` (same production code in test
checkpoint `df15c451b80f139489cc3d99741b38026d39d99e`), no divergence was found in
this finite ordinary-label matrix. No production repair is needed for the old
explicit-empty admission claim: `426992a6310e3f39183c0463857cb925a46c8578`
already rejected SecAction literal-empty messages, and
`533ab71bdeab6590fb2de8fb5c2ab3f21b312a7a` generalized that validation to ordinary
message metadata. Later empty-expanded SecAction event handling (including
`9460bee1618cca085341bba2ec56f869aa583b5d`) also predates this checkout. The old
ACT record's claims about accepting/retaining literal `msg:''` describe history,
not this revision. PR #141 and #834 discussions were read before reconciling.

This change adds permanent public-API regressions and fresh paired evidence;
it does not change engine loading, runtime, dependencies or supported scope.
The general validation remains in `compile.rs`; no rule-ID or fixture handling
was added to production.

## Inputs and observations

`cases.txt` identifies all **24 physical configs**. Each has ordinary SecAction
messages `orchard before` / `orchard after` around one subject (ID 267402).
Subject is either unconditional SecAction or a SecRule matching GET. Twelve
variants per kind: absent msg, tag-only, nonempty `plum`/tag `pear`, one ASCII
space, missing-header expansion, nolog/noauditlog, nolog/auditlog,
log/nolog/noauditlog, nolog/noauditlog/log, empty final `msg:''`, empty nonfinal
`msg:'',log`, and bare `msg:,log`. No numeric action metadata framing or TX
assignment/destination is used. IDs serve only to associate observations.

Each config is loaded once via memory and once via file APIs: **48 paired load
observations**, 36 accepted and 12 rejected. Each accepted ruleset is reused
for fresh GET, HEAD, GET transactions at `/orchard`, no headers/body, request
headers phase only: **108 paired transactions**. All accepted native loads
return 3; processURI and processRequestHeaders return 1, intervention state is
nondisruptive/status 200. Rust returns Continue. These API-specific return values
are asserted separately, not treated as proof of message equivalence.

Both sides reject all final/nonfinal literal-empty and bare-empty forms. Rust
also asserts typed Syntax for every rejected memory input. No transactions or
partial-load runtime behavior are claimed for these rejected configurations.

For accepted subjects, the following ordered delivery/retention behavior agrees:

| Variant | SecAction subject | SecRule subject on GET (HEAD never matches) |
| --- | --- | --- |
| absent / tag-only | omitted | retained, empty message (tag retained if declared) |
| nonempty | `plum`, tag `pear` | same |
| one space | exactly one space | same |
| missing-header expansion | omitted | retained, empty message |
| nolog/noauditlog | omitted | omitted |
| nolog/auditlog | `plum` | `plum` |
| log/nolog/noauditlog | omitted | omitted |
| nolog/noauditlog/log | `plum` | `plum` |

The before/after labels remain in order for every accepted transaction, including
when the subject is absent/suppressed/nonmatching. Third GET repeats first GET.
Native callback and retained record streams, and Rust `Observer::on_log_delivery`
and `retained_messages`, agree on rule IDs, order, message, data and tags.
Legacy Rust `messages()` is deliberately not conflated with retained/audit-only
membership. No rendered error-log or audit-file byte equivalence is claimed.

## Evidence and reproduction

- `fixtures/`: complete actual input bytes, shared by both clients.
- `native.cpp`: newly compiled public C++ client, no instrumentation.
- `native.out`: complete deterministic callback/retained projections from this run.
- `native.err`: raw native runtime version and parser diagnostics.
- Rust client/regression:
  `crates/modsec/tests/message_logging/empty_message_reconcile.rs`, under the
  existing `message_logging` binary; prints its full observed stream and compares
  it to `native.out`. A failure does not regenerate/overwrite native expectations.
- `versions.txt`: initial Rust SHA, compiler versions, pkg-config version/link flags,
  official archive and installed shared-library hashes. Installed runtime reports
  `ModSecurity v3.0.17 (Linux)`. All 458 archive `src/` C/C++/lexer/parser source
  files were byte-compared with `/opt/modsecurity-3.0.17` and were identical.
  The archive hash is Appendix A's
  `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
  Installed optional components/link requirements are recorded by the supplied
  pkg-config file; these fixtures do not exercise optional operators/processors.

From a clean checkout in the supplied image:

```sh
root=verification/gaps/ACT-MESSAGE-VISIBILITY-001/reconcile
g++ -std=c++17 "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/msg-reconcile-native
/tmp/msg-reconcile-native "$root" > /tmp/msg-reconcile-native.out 2>/tmp/msg-reconcile-native.err
diff -u "$root/native.out" /tmp/msg-reconcile-native.out
cargo test -p modsec --test message_logging --locked empty_message_reconcile -- --nocapture
```

Projection rules are explicit in both clients: absent msg/data metadata maps to
an empty field; literal values (including the space) and ordered tags are
preserved. Transactions remain separate ordered GET/HEAD/GET blocks. The native
callback uses RuleMessageLogProperty, not rendered text; random IDs/timestamps
are never requested. Load API spelling/error text is reduced to accept/reject;
raw native diagnostics remain separately preserved. No event is deduplicated.
No environment dump, traffic, external service or previous suite archive used.

## Engineering checks and limits

Initial targeted regression passed: 1 test, 260 filtered out. Subsequent exact
checkpoint build/test/fmt/Clippy logs and results are linked from the PR. Checks
are tracked separately; none is a workspace acceptance or random run. A required
clean locked build uses a new isolated target directory with sccache disabled;
the warmed workspace target is preserved and inherited RUSTFLAGS unchanged.

Safety inventory for this change: **no added, modified or indirectly affected
project-authored unsafe/FFI production objects**, contracts, dependencies,
thread/lifetime guarantees or implementations. The C++ executable is a separate
reference-only verification client, never linked into production. This inventory
is not safety clearance for existing engine wrappers. Driver was notified.

Boundaries: phase 1, ordinary ASCII label strings, this fixed matrix only. No
chains, updates, persistence, response phases, numeric framing, TX destinations,
rendered logs, audit serialization, full official/CRS suite, random verification,
coverage, performance or final acceptance claim. No original failing-before
execution is invented: the production bug is already repaired at checkout.
Gap closure remains pending independent confirmation of this exclusion evidence.
