# Response header metadata projection (T-2639)

## Scope and provenance

Author-side offline public API comparison against unmodified ModSecurity 3.0.17;
not independent verification or universal compatibility. Assigned BEFORE revision:
`36be02a8c3dd236da51573494dfbdcc0ef0a06e1`. All input is local, synthetic garden
text: GET /garden, request X-Garden: request-pear, response status 200 HTTP/1.1,
Content-Type: text/plain, body `garden pear`. No network, instrumentation,
detector, query/form, audit logger changes, or historical raw data.

Reviewed the applicable `verification/header-garden/README.md` receipt first:
it covers different labels without an unselected Content-Type header. It does
not cover this complete response-dictionary collision/projection case, or count
metadata. Its confirmed executions were not repeated.

Native pkg-config version: 3.0.17. Release archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
GNU C++ 14.2.0; rustc 1.100.1 (20ddd0171), Cargo 1.100.1 (3acc79c0c),
nightly rustfmt 1.12.0-nightly (cb1dc3302d). Inherited Cargo settings,
locked dependencies, no feature/dependency changes. Native runtime version is
checked by the client. No environment/settings dumps are retained.

## Reproduction and raw evidence

```sh
sh verification/response-garden/reproduce.sh /tmp/response-garden
```

Fresh public C++ and Rust clients load each physical config once and reuse it
for ten labelled transactions; all five phases complete. Native requires return
1 for each phase, Rust requires successful results. The return types are not
numerically equated. Twelve configs cover response values/NAMES, bare/literal/
pattern selectors, direct and count, phases 3/4/5, later TX read rules. Controls
include distinct labels, changed spelling, repeated labels in both orders,
empty value, absence, contrasting request header, and repeat after absence.

`before/` is the actual paired output at the assigned production revision.
Four pattern streams differ; eight bare/literal streams agree. `after/` stores
all twelve actually agreeing streams after the fix (120 paired transactions).
D records callback delivery; R retained message/data; T transaction sequence.
No data normalization, sorting, or timing/ID capture. Native and Rust consume
identical configs and input. Permanent regression also checks public TX readback
against the immutable native read-rule records and all Rust phase outcomes.

`minimized/` removes TX replay and phases 4/5: one ordinary rule, one transaction,
two custom labels plus the valid Content-Type header. Both direct and count
minimal counterexamples were executed on native, BEFORE Rust in a scratch
checkout verified as the assigned SHA, and AFTER Rust. Reproduce using each
`minimized/*.conf`, `minimized/inputs.tsv` and the same clients. `.before.rust`,
`.native`, `.after.rust` are actual outputs, not excerpts of the matrix.

Early client drafts had invalid native action quoting/separators and a pattern
alternation spelling, then an unsupported regex count operator. These were
corrected to common accepted syntax before collecting retained streams. The
error-path Rust test initially assumed count patterns validated on load; actual
existing behavior defers that error until phase execution. The permanent test
now asserts that structured runtime error, separately from direct load errors.
Those setup/test expectation failures are not compatibility evidence.

## Root causes and boundaries

1. Pattern metadata/TX effects rebuilt a dictionary from successful,
family-prefixed matches. Filtering before ordering changes buckets when an
unselected Content-Type participates. Reuse the existing safe full-header
projection model with response physical names, then select successful contexts.
Keep case/name/value and capture snapshots paired; route ordinary scalar
selection, TX replay and retained logdata through the same projection.
2. Response pattern count names omitted the existing count metadata formatting:
`RESPONSE_HEADERS_NAMES:/^X-/` instead of native
`RESPONSE_HEADERS_NAMES:regex(^X-)` (likewise response values). Extend only the
metadata family list; counting and operator semantics do not change.

No logger implementation changes. Direct pattern changes are gated by the
existing ordinary positive single-target classifier (not chains, multiMatch,
updated targets, mixed selectors, or negated regex). Request projections retain
their prior helper behavior. Counts only change the two response family names.
No claims about arbitrary actions/operators, plural macros, full enumeration,
rehash universality, other response status/body processing, or detector behavior.

## Direct/indirect §6.4 assessment

Only production file: evaluate.rs. New `header_pattern_indices` is a safe
extraction of the existing request-name helper. Directly affected safe objects:
`evaluate::ordinary_header`, `evaluate::request_headers`, the helper and wrapper.
Indirect safe paths: `variables::collection_indices` -> `collection_order::indices`,
matched-context/capture selection, state macro expansion and TX assignment,
retained/delivered message construction. No added FFI calls, pointer operations,
unsafe blocks/functions/impls, dependency or ownership/lifetime changes.
Existing regex matching still calls the same safe `regex::Regex` interface on
the same inputs; no project-authored unsafe object identified as affected.
Unrelated detector/XML/clock wrappers are not assessed. Reviewers must verify
this inventory; ordinary QA is not Safety evidence or a safety proof.

## Checks

Commands and exact checked revision are recorded separately in CHECKS.md when
complete. Individual ordinary tests only, including §2.1; no broad test runs.
Gap RESPONSE-GARDEN-PROJECTION-001 remains open pending independent verification.
