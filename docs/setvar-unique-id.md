# Host-supplied UNIQUE_ID in setvar

Ordinary `SecRule` and `SecAction` TX setvar right-hand sides now expand
`%{UNIQUE_ID}` from the request's host-supplied unique ID. Expansion preserves
bytes (including an explicitly supplied empty value); omission remains a
missing-variable error. No synthetic ID is generated, and this public ID is
separate from any internal observer/transaction token. The value is read from
the current request on every action, so reused rules do not retain a prior
transaction's value.

Regression coverage frames the ID with literal text, then checks the assigned
TX value in a subsequent rule, including a preceding TX macro, empty and
omitted inputs, and two sequential transactions sharing one compiled ruleset.
Native v3.0.17 comparison (evidence artifact `2c09911a-6491-499a-ba2b-07eb7267390d`)
used initialized transactions (`processConnection`, URI, headers/body) and
interleaved apple/pear transactions. Native v3.0.17 creates a distinct,
nonempty ID when constructor ID is omitted; explicitly supplied empty remains
empty. UNIQUE_ID, TX assignment and retained error-log attribution agree per
transaction. Without `processConnection`, rule reads are empty in both phases
for every constructor mode even though the retained log tail can contain an
ID. The Rust default intentionally remains unchanged: omission is still a
missing-variable error and explicit empty remains empty. Hosts needing a usable
effective ID can opt in with `Request::with_effective_unique_id`; it is borrowed
and byte-preserving, and does not change `Request::unique_id()` (the supplied
value). Transaction `unique_id()` and rule/macro reads use the effective value.
For callers that want a generated ordinary correlation label, `EffectiveUniqueId::prepare()` returns an owned label. Keep it alive and pass `as_bytes()` to `with_effective_unique_id`; it remains opt-in and does not change the raw `Request::unique_id()` value. Labels are process-local monotonic correlation values, not secrets, and do not promise global uniqueness. The Rust side does not synthesize a fallback, including after host errors. These results cover only the measured initialized local request path.

## Transaction-owned host correlation

`RuleSet::transaction_with_correlation(request)` is an additive convenience path:
when no effective request label is supplied, it allocates a process-local
monotonic label owned by that transaction. The returned transaction exposes it
through `correlation_id()`, while the legacy raw `unique_id()` remains `None`.
Explicit labels, including empty labels, and effective override precedence are
unchanged. The generated label is stable across interleaved transactions and
borrows no caller buffer. Allocation exhaustion is returned as
`EffectiveUniqueIdError`. On this opt-in path, ordinary `UNIQUE_ID` variable
and macro reads, TX expansion, and retained rule text use the same generated
label. The raw request `unique_id()` remains absent, and ordinary transaction
creation does not generate a fallback. The label is ordinary
local correlation only, not a secret or authentication/session/tracking value.
See regression `transaction_correlation` (Gap follow-up under §5.5).
