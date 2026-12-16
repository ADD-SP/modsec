# T-1727 participating native measurement

## Subject and bounds

Native-only participating design measurement, not independent verification, Rust evidence, safety evidence, or full compatibility proof. Offline synthetic fruit/pass/log rules only. Public unmodified v3.0.17 API, no instrumentation, traffic, response-body access/execution, intervention or security testing. No repository changes or production dependencies. Rust author owns before/after measurements, permanent regressions, typed error tests, bilingual docs and Gap integration.

Source tar SHA-256: f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. Runtime: ModSecurity v3.0.17 (Linux), /usr/local/lib/libmodsecurity.so.3. All 487 source/header files in the tarball's src/ and headers/ applicable extensions match installed source tree; no differing or missing files. This does not prove build-product provenance cryptographically. See source-comparison.json and provenance.stdout for exact allowlisted compiler, platform, linked dependencies, build flags and source/library hashes. Reference is Apache-2.0 (native-LICENSE). Cached same-day published advisory metadata from the existing public T1657 study is copied as advisory-metadata.json, with original retrieval timestamp/source and affected-version ranges; it includes an advisory affecting <=3.0.17. No advisory reproduction, network request, dependency change or claim of security validation was performed. Reference-only offline use does not imply production admission.

## Reproduce

Extract into scratch; `cd t1727-native && bash run.sh`. Requires existing reference installed at /usr/local and source/tar paths from Appendix A. C++ build uses `g++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o native`. Invocation: `./native shared.conf inputs.tsv >native.stdout 2>native.stderr`. Full source, executable, deterministic fixture generator, exact physical rules/input bytes, commands, all raw stdout/stderr, summary and normalized results are retained. `summary.stdout` records successful assertions. Compiler diagnostics are empty. Native stderr is ordinary default logger output, not a command failure. Raw time-based unique IDs remain unchanged there; normalized.json uses input case names to associate transactions and does not consume stderr or normalize message bytes. The raw output does not print nondeterministic transaction IDs. Identical rules are loaded once; 49 independent transactions run in exact inputs.tsv order, sharing engine/rules only.

Call order for every case: processConnection(127.0.0.1,1234,127.0.0.1,80), processURI('/palette','GET','1.1'), optional attachment before phase1, processRequestHeaders(), optional attachment between1/2, processRequestBody(), optional attachment after2, processResponseHeaders(200,'HTTP/1.1'), processLogging(). Attachment means ordered addResponseHeader(string,string) calls. Request body has no appended bytes. There is NO processResponseBody(), response-body append, phase4 rule, response-body-access directive, or response-body variable. Phase5 is deliberately invoked after phase3; no phase4 conclusion is inferred. All fixtures are UTF-8/ASCII text serialized as hex header pairs. '-' means zero headers. Native has no atomic “attach empty header slice” operation; attached-empty and no attachment are observably the same no-op here. Other Rust lifecycle guards and host None/present-empty distinctions cannot be inferred from this native client.

## Measured results

Accepted rules: load=40. All connection, URI, phase1/2/3/5, and header-add calls returned 1 in all 49 transactions. One ruleset supports scalar logs, exact predicates, an intentionally missing mango predicate, per-phase TX copies, downstream copy logs and TX pear predicates. Public host observations use anchored RESPONSE_CONTENT_TYPE.resolveFirst(), TX collection resolveFirst(), and retained tx.m_rulesMessages entries' m_rule.m_ruleId/m_message/m_data. Scalar null is explicitly recorded, distinct from bytes; this native anchored helper returns null for empty scalar, unlike the Rust projection API.

For every nonempty label:

| Attachment | phase1 scalar/text | phase2 scalar/text | phase3 / phase5 scalar/text |
|---|---|---|---|
| before1 | attached token | attached token | attached token |
| between1_2 | empty | attached token | attached token |
| after2 | empty | empty | attached token |
| none | empty | empty | empty |

Original saffron/indigo parameterized values yield text/saffron and text/indigo respectively, with these timing results. New pear/plum witnesses agree. Header-name case is ignored; value case is preserved (Text/Pear differs from text/pear). Parameter text after first semicolon is removed; surrounding whitespace before semicolon is retained. Duplicate-last selects plum after pear, while duplicate-empty clears pear. Empty, unrelated-only, zero-header and leading-semicolon controls yield empty text. Exact scalar match IDs reflect those values; mango miss never emits. Fresh absent→pear sequences after each timing batch show no cross-transaction leakage.

Per-phase setvar copies equal that phase's scalar, and retain their original values through phase5: between1_2 leaves TX.p1 empty; after2 leaves TX.p1 and TX.p2 empty even once scalar becomes nonempty. Every retained earlier message's ID, message and logdata bytes remain unchanged through later stages. summarize.py verifies stage return success, immutable ordered message prefixes, scalar logdata, TX copies and miss absence. summary.tsv includes all per-case scalar values, final earlier-stage TX values and ordered final message IDs. normalized.json preserves all host/stage reads and retained messages for exact comparison. Matches' logdata includes both scalar and MATCHED_VAR; no final-state reconstruction substitutes for retained readbacks.

## Earlier timing regression context / limitations

The existing verification/gaps/response-content-type-phase3-native.cpp early control executes phase1 WITHOUT adding response headers first; attachment happens afterward. It demonstrates absence-before-attachment only, not invisibility of an already attached scalar. Existing crates/modsec/tests/response_content_type.rs:231-239 supplies response headers at transaction construction but asserts no phase1 effect. Native before1 measurements here show early text visibility, so this existing assertion needs input-timing analysis rather than a blanket phase restriction. No disruptive rule from those older files was executed here. The active author must confirm the Rust supported input path, preserve valid assertions, and document any genuinely non-equivalent host timing. This measurement alone cannot establish the Rust difference remains on current code.

No count targets, collection projection, MIME eligibility, body selection, detectors, phase4, arbitrary byte inputs, host borrowing, ownership or unsafe behavior were tested. No §6.4 implementation impact arises from this scratch-only evidence; implementation impact remains author's assessment. No random-count claim. Normal/edge/fresh native witnesses and native empty-operator load rejection are evidence, not a substitute for Rust typed-error tests.

## Adapter corrections preserved

First configuration used empty `@streq `: native rejected it at shared.conf line9; exact rejected file/output are initial-empty-streq.*. Final empty predicate is supported `@rx ^$`. An initial client dereferenced null from public scalar resolveFirst before attachment, causing an adapter-only segmentation fault (exit139), not a native finding. initial-null-client.cpp preserves that incorrect client; do not execute it. Final native.cpp checks null. No crash result contributes to findings. Final build/run/summary completed successfully after both corrections. No core or process environment is archived.
