# Host-supplied UNIQUE_ID in setvar

Ordinary `RuleSet::transaction(request)` does not synthesize a correlation
label. Ordinary `SecRule` and `SecAction` TX setvar right-hand sides expand
`%{UNIQUE_ID}` from the request's host-supplied unique ID; expansion preserves
bytes (including an explicitly supplied empty value), while omission remains a
missing-variable error. This public ID is separate from any internal
observer/transaction token. Reused rules do not retain a prior transaction's
value.

The additive opt-in `RuleSet::transaction_with_correlation(request)` path
provides an effective label for an omitted request ID, owned by that
transaction. On this path ordinary `UNIQUE_ID` variable and macro reads, TX
expansion, and retained rule text all use the same effective label. The raw
request `unique_id()` remains `None`; the generated value is exposed separately
through transaction `correlation_id()`. Explicit labels, including empty
labels, and effective override precedence are preserved. This transaction-owned
label does not borrow a caller buffer and remains isolated across interleaved
transactions. Allocation exhaustion is returned as `EffectiveUniqueIdError`.
It is ordinary process-local correlation only, not secret, authentication,
cookie, token, tracking, session, or security data.

Regression coverage frames IDs with literal text, checks assigned TX values
in subsequent rules, and covers preceding TX macros, empty and omitted inputs,
and multiple transactions sharing one compiled ruleset. Native v3.0.17
comparison (evidence artifact `2c09911a-6491-499a-ba2b-07eb7267390d`) used
initialized transactions (`processConnection`, URI, headers/body) and
interleaved apple/pear transactions. Native v3.0.17 creates a distinct,
nonempty ID when constructor ID is omitted; explicitly supplied empty remains
empty. UNIQUE_ID, TX assignment and retained error-log attribution agree per
transaction. Without `processConnection`, rule reads are empty in both phases
for every constructor mode even though the retained log tail can contain an
ID. These observations cover only the measured initialized local request path.
The ordinary Rust transaction path retains its existing missing-ID semantics;
the new effective behavior is explicitly opt-in.

`Request::with_effective_unique_id` remains available for a caller-supplied
effective override. It is borrowed and byte-preserving, and does not change raw
`Request::unique_id()` (the supplied value). `EffectiveUniqueId::prepare()`
can produce an owned label for that manual API; the transaction-owned opt-in
path avoids requiring callers to prepare or retain such a buffer. See
regression `extension_regressions transaction_api_contracts::transaction_correlation::` (Gap follow-up under §5.5).
