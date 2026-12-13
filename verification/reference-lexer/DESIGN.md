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

## Increment 2 status (parser-call token events and byte decoding)

`apply_parser_observer.py` fails closed unless the pinned generated parser has exactly one expected `yylex(driver)` call site. At that call site it binds the returned `symbol_type::kind()` through a const reference, emits the upstream symbol spelling and Bison range to `MODSEC_LEX_TOKEN_OBSERVATION_FILE`, and only then moves the symbol into parser lookahead. The event stream is separate from stdout/stderr. `decode_tokens.py` maps those one-based line/column ranges back to slices of the exact UTF-8 source bytes and emits half-open byte offsets plus base64 bytes. When supplied raw Flex match JSONL, the decoder associates every overlapping raw match record with the token; tests include multibyte characters and invalid ranges.

This remains experimental. Bison source positions are assumed to count Flex input bytes and must be independently verified in the actual observer build. The decoder links token spans to overlapping raw Flex match records, but this association has not yet been confirmed against a running observer. Lexical diagnostics are not yet captured as structured records, and no observer binary or pristine/instrumented semantic transparency run has qualified any output. The token hook and decoder must not be treated as a formal oracle.

## Instrumented build smoke result (experimental)

At checkpoint `680b2ebdd6a191aa06b25cbaa8490003656be53e`, an isolated writable copy of `/opt/modsecurity-3.0.17` was patched with both the parser hook and raw scanner prototype. The archive hash matched the required `f283b33d...b671a50`; build tools were GCC 14.2.0, Flex 2.6.4, Bison 3.8.2, with configure flags recorded in artifact `b10ab7c9-640f-41d4-a028-2a5d9b939843`. Instrumented `make check` completed successfully: 5,123 passed, 0 skipped, 0 failed (artifact `26db7806-62dc-4046-93ae-c692941fdbc1`). The pristine copy independently reports the same aggregate result (artifact `e947fab3-69fc-47e7-8363-52225a53f35c`). These are aggregate smoke outcomes, not saved per-case output equality or parser-visible state comparison. Observation environment variables were not enabled during `make check`; no token capture was qualified. §5.1 transparency and formal use remain blocked.

## Synthetic parser-call observation smoke (experimental)

The parser hook and scanner hook were exercised together in another fresh copy of the pinned source. Flex 2.6.4 regenerated `src/parser/seclang-scanner.cc` from the patched `.ll` before build; the official rules-check utility loaded only a local synthetic `SecRule` containing multibyte `café`. It exited successfully and emitted 13 parse token events plus raw scanner match records. Evidence: raw matches `2ebd284a-64be-47ab-97a2-bf3485354500`, tokens `2a7ef1d7-9c83-434a-9952-20b828dbb66b`; corrected JSON-escaped token stream `3f321471-11ca-4634-8c44-80c51bd0d101`; decoded output `c0867577-3dec-48b0-8080-3de3c6eefac2`. The decoder now uses the parser end position to select the last overlapping Flex match ending at that byte boundary, so leading whitespace and quote delimiters are not included in the selected token's exact raw bytes. The synthetic UTF-8 token `café` maps to source byte range `[57,62)` and raw bytes `63 61 66 c3 a9`.

Important limitations surfaced by this smoke: the Bison start location itself can include preceding whitespace/quote delimiters; it is not a token byte start and must not be used as one. The raw scanner stream also contains a trailing byte range `[65,66)` beyond the 65-byte config file while EOF is located at byte 65, suggesting scanner input normalization or offset accounting that must be investigated. The decoder now rejects every out-of-source scanner span and every scanner payload that differs from source bytes, including records that would otherwise be unselected; it therefore rejects this smoke capture rather than silently retaining invalid evidence. This is a defensive check, not a resolution of the scanner's extra-byte accounting. `observed_offset` is process-global but is reset in `Driver::scan_begin` for each non-empty scanner buffer. The stream is opened once per process and records have no buffer identity, so repeated parses can restart offsets without provenance; only fresh single-input observer processes are currently trustworthy. No pristine/instrumented per-case process-stream comparison was performed for this fixture, and no structured lexical/syntax diagnostic stream exists. The output remains experimental and not a formal oracle.

### Scanner input / synthetic EOF diagnosis

Inspection of the pinned v3.0.17 input path narrows the extra byte cause: `Driver::parseFile` reads the file byte-for-byte with `istreambuf_iterator`, `Driver::parse` copies that exact string to `buffer`, and `Driver::scan_begin` passes `buffer.c_str()` to Flex `yy_scan_string` (which scans `strlen(buffer)` bytes; Flex's two end-of-buffer sentinels are not input). The scanner's `<<EOF>>` rule in `seclang-scanner.ll` synthesizes a `NEW_LINE` parser token at EOF. Therefore the raw observer's final one-byte LF record is an EOF-action observation, not evidence that `parseFile` appended an LF to its scanner input. `YY_USER_ACTION`/the raw-match hook is unsuitable for interpreting that synthetic EOF action as a source byte. This diagnosis is grounded in source-path inspection and the retained synthetic capture; an instrumented rebuild/regression that labels or suppresses the EOF event is still required before span output is usable.

The adapter launches a fresh observer process for each JSONL case, so offsets cannot leak between adapter cases. `scan_begin` resets the process-static offset for each non-empty buffer, but the observation stream carries no buffer identity; multiple parse/buffer lifecycles in one process can therefore produce duplicate/restarted ranges without provenance. The adapter’s one-case-per-process policy is the only supported boundary until records identify their source buffer and repeated-input behavior is tested.
