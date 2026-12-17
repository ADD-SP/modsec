# Request-target query arguments

## Design and behavior

During request-header processing, the transaction parses the query component of its request target and exposes it through `ARGS_GET` and the ordinary argument resolution path. Parsing is byte-oriented and uses the existing form decoder: duplicate fields and empty names/values are retained, `+` and percent escapes are decoded, and no UTF-8 conversion is imposed. A target without `?` has no query source; a target with an empty query has a present, empty source. Decoded values are cached in transaction-owned storage; unchanged data can borrow from the request target. No parsed state is shared between transactions.

Explicit host-provided query arguments and legacy host-supplied arguments remain authoritative, including an explicitly empty legacy argument list. Query arguments are combined with a separately provided form source without modifying the original request. Parsing limits are 1 MiB and 10,000 fields. A parse-limit error fails request-header processing rather than silently accepting a truncated set.

## Scope and evidence

This documents the focused query ingestion increment, not general ModSecurity compatibility. The permanent `request_variable_rules` and `request_fields` tests cover URI-derived matching/decoding, absent and empty inputs, duplicates, host override behavior, byte handling, and transaction isolation. Workspace tests also retain the §2.1 three-transaction example and the body/count/threshold regression coverage integrated from mainline.

Focused native public-API comparison evidence in PR #162 used one benign `ARGS_GET:fruit` rule with literal match, percent-decoded match, absent query, and a nonmatching value. Rust Engine and unmodified local libmodsecurity v3.0.17 reported matching outcomes. Exact harness/API steps and output are in the PR discussion. Duplicates, empty components, and host overrides were not included in that oracle comparison; this is not broad compatibility proof.

No body processor/access integration, size/count variables, numeric operators, new dependencies, unsafe code, or live network tests are part of this query feature.

## Ordinary substring reason metadata

For phase-1 positive literal `@contains` on unencoded origin-form query values,
`Transaction::message_match_reason` and the host log observer expose authentic
origins and first-substring spans for bare `ARGS` or one literal `ARGS:key` /
`ARGS_GET:key`. One hit uses `MatchReason::ArgumentSubstring`; multiple physical
hits use `ArgumentSubstringMultiple { candidates }` in native reference order.
Equal adjacent values remain separate. Each candidate's `reference()` renders
its operator span, original variable span, and transformation path. Currently
only no transformation or one built-in `t:lowercase` is supported; the latter
is recorded even if the bytes were already lowercase. Metadata does not reorder
evaluation/actions or replace singular match selection.

This is not full log-line compatibility. Chains, multiMatch, encoded origins,
other transformations and host-supplied arguments remain outside this metadata
slice. The focused evidence and the separately open bare multi-key singular
selection difference are recorded in
`verification/gaps/argument-substring-reference/multiple-lowercase/README.md`.
