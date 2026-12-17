# Ordinary query substring reference facts

`Transaction::message_match_reason(index)` now exposes
`MatchReason::ArgumentSubstring(ArgumentSubstringMatch)` for a narrow production
slice. Hosts can receive the same facts synchronously by overriding
`Observer::on_log_delivery_with_match_reason`. Its default forwards exactly once
to the previous metadata callback. Existing public event/message/argument struct
literals are unchanged. `RuleMessageContext` still associates the occurrence with
the transaction, phase and declaration; `RuleMessage` remains action metadata.

For an automatically parsed origin-form query and an ordinary phase-1 positive,
nonempty literal `@contains`, a bare `ARGS` or literal keyed `ARGS`/`ARGS_GET`
selector with exactly one successful physical value can expose:

- actual selected variable name and operator subject bytes;
- the first matching substring byte offset and length (`o`);
- the parsed variable's original request-line offset and length (`v`).

`facts.reference()` renders just `oOFFSET,LENGTHvOFFSET,LENGTH`. It does not render
an error-log line, quote/escape a field, or change delivery policy. The native
`RuleMessage::errorLog()` includes this value in `[ref "..."]`; its timestamps,
correlation, duplicated host suffix and prose are not synthesized by this API.
Audit serialization and debug verbosity are separate work, not changed here.

Example: `GET /basket?fruit=ripepearpear`, literal operand `pear`, produces
`o4,4v18,12`. Repetition within the value selects the first substring only.
Nonmatching fields before/after the selected occurrence retain their physical
position; equal strings never identify an occurrence. Parsing records origins,
and evaluation captures the successful span while executing Contains. Safe slice
identity carries the selected occurrence through existing collection ordering;
there is no post-hoc value/name search, operator replay or expected-output lookup.

## Limits

No reference explanation is promised for multiple successful physical values,
name selectors, body/form arguments, host-supplied arguments, transformations
(including trim), encoded/plus/fragment URLs, non-origin-form targets, dynamic or
empty operands, negation, chains, multiMatch, target updates, or later phases.
Those rules retain existing execution behavior and return no supported argument
explanation. Unsupported metadata does **not** mean no match. Remaining work is
tracked by `ARGUMENT-SUBSTRING-REFERENCE-001`; this is not full log compatibility.

Reproduction, native source rationale and raw native/Rust observations are under
`verification/gaps/argument-substring-reference/`. Tests are modules in the existing
`message_logging` target; select them with:

```sh
cargo test -p modsec --test message_logging --locked argument_substring -- --nocapture
```

No dependencies or unsafe/FFI contracts were introduced or changed. Existing
regex/clock/FFI paths have unchanged inputs and invariants; this new literal
substring path uses only safe byte slices. Independent review remains required.
