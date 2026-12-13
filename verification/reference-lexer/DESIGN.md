# Reference lexer observer design and acceptance criteria

## Scope and isolation

The v3.0.17 reference is the unmodified upstream source archive identified in Appendix A. Build an isolated writable copy for observer instrumentation; never patch or use the installed `/usr/local` library as the source of instrumented behavior. The observer is diagnostic-only and emits a separate machine-readable stream. It must not alter tokenization, parser inputs, error handling, logs, or reference return values. No production Rust engine is linked or invoked.

Use only local synthetic rule snippets. Preserve upstream source and patch provenance, archive SHA-256, compiler/dependency versions, build flags, relevant environment, command lines, and test inputs with evidence. No external targets or live traffic.

## Observation record

Each token record includes its original token identity, semantic category, exact matched bytes (base64), and half-open byte offsets `[start,end)` into the exact UTF-8 source bytes. Diagnostics are separate records carrying diagnostic kind/message and byte location/range when the upstream path exposes it. Do not infer byte positions from display columns or re-encode token text. Preserve stderr and process status independently from the observation stream. The observation channel must not be mixed into upstream stdout/stderr.

## Batch and parity harness

The batch adapter accepts JSONL source records and captures exact input record, observer stream, stdout, stderr, and exit status for every case. It refuses evidence-directory reuse and continues after per-case observer failure. A parity command can run identical cases/configuration against pristine and instrumented isolated builds, retaining both raw process result sets and producing a machine-readable per-case equality summary for exit status, stdout, and stderr. Observation output itself is expected to differ and must be excluded. This process-only check does not compare parser-visible effects and is insufficient alone to qualify observations. A mismatch or missing coverage means the affected observations are not qualified for formal compatibility judgments.

## Acceptance criteria

1. Verify pristine source archive identity and document isolated-copy provenance.
2. Demonstrate observation-only output for tokens, exact byte spans including multibyte input, and lexical diagnostics without contaminating upstream streams.
3. Exercise batch success, malformed input, observer failure, and evidence retention using benign synthetic fixtures.
4. For every instrumented path under test, run pristine/instrumented builds with identical build conditions and inputs; preserve raw evidence and report all differences, including failures.
5. Keep known parity gaps explicit. Until independent review and §5.1 transparency checks pass, label output experimental and not a formal oracle.

Current status: process-level parity helper and transport tests exist; token/span/diagnostic observer and semantic transparency checks are absent. No instrumented observation is qualified.

## Increment 1 status (raw match capture)

A patch prototype is provided in `patches/0001-raw-matched-bytes.patch`. It
captures each Flex match's original bytes as hex with half-open byte offsets
in a JSONL file selected by `MODSEC_LEX_OBSERVATION_FILE`; stdout and stderr
are untouched. This is deliberately only a raw-match primitive: it does not
associate match records with returned token identities/categories or lexical
diagnostics. It has not yet been built or subjected to pristine/instrumented
semantic parity, and is not qualified for formal comparisons. Exact offsets
also require testing scanner behavior on multibyte and discarded matches.
