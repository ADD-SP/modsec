# SecLang front end: generators, grammar, and current limits

This document records an implementation choice and a description of the current frontend, not a compatibility claim. The goal is alignment with ModSecurity v3.0.17 observable rule loading and execution; token, parser, AST, and intermediate-representation identity is neither required nor asserted. Reference observations and the feasibility evaluation are summarized from design evidence artifacts `d8222a1b-6b26-479e-b823-22283487119a` and `3be1dd63-0fa3-435e-81cc-51a96c7881aa`.

## Generator evaluation and decision

Lexer and parser generators were evaluated separately, as required by the project.

### Lexer candidates

- **Logos 0.15.1 — selected.** The feasibility prototype compiled and exercised byte-source patterns, spans, callbacks, priorities, and scanner morphing. `[u8]` input preserves arbitrary bytes (including `0xff`) without imposing UTF-8. It is used by `src/seclang/lexer.rs` for four generated token vocabularies: line fields/directives, action lists, target lists, and operator expressions.
- **lrlex 0.13.10 — considered, not selected.** Its inspected lexer API is based on `&str` and string spans. A reversible byte-to-Unicode mapping is possible, but adds mapping and offset hazards for byte-oriented input. It was not established to be incapable, nor was a complete performance comparison made.

Logos does not provide Flex's full start-condition stack and rewind facilities. This frontend instead chooses a generated lexer for each grammatical field and uses ordinary Rust code to select the vocabulary, map generated tokens, cook field values, and construct source spans. This is an adapter around generated recognition, not a handwritten replacement lexer. The current production lexer is a deliberately smaller implementation than the research feasibility prototype; generator feasibility is not evidence of full scanner coverage.

### Parser candidates

- **LALRPOP 0.22.2 — selected.** Its external-token interface accepts caller-supplied payloads and `(start, token, end)` locations, so the byte-oriented Logos output can feed it directly without a UTF-8 source lexer. A direct transcription of the reference grammar was experimentally ambiguous (for example, `VARIABLE_GLOBAL FREE_TEXT_QUOTE_MACRO_EXPANSION` has competing selector/literal parses). The research grammar refactoring retained alternatives while adding explicit macro delimiters, dynamic-selector distinctions, and runtime-string boundaries; its generated parser compiled and accepted/rejected the sampled token fixtures.
- **lrpar 0.13.10 — considered.** It is a genuine parser-generator alternative and its Yacc model is close to the reference grammar. Its usual non-streaming lexer span helpers carry UTF-8 contracts, requiring an adapter for byte input. No full grammar comparison was run, so it is not rejected as incapable.
- **Pest 2.8.3 — considered.** Its inspected parser entry point takes `&str`; PEG ordered choice and lack of direct left recursion would also require grammar rewriting. Byte remapping is more work than the successful external-token path. This is a tradeoff, not proof that Pest cannot be used.

The current parser uses LALRPOP productions in `src/seclang/parser.lalrpop`; LALRPOP-generated logic is built through `build.rs`. Rust semantic actions adapt generated productions into this project's AST and structured errors. The lexer/parser adapters are handwritten glue; token recognition and grammar recognition are generated. Parsing itself does not consult registries, read resources, or create executable code.

## Current productions and spans

The current grammar accepts an ordered sequence of end-delimited lines, with empty/comment lines omitted. A line contains one of: `SecRule`, `SecAction`, `SecDefaultAction`, `SecMarker`, `SecRuleUpdateActionById`, `SecRuleUpdateTargetById`, or a generic directive with fields. A `SecRule` consists of target field, operator field, and optional action field. Separate productions parse comma-separated actions, pipe-separated targets with `!` and `&` modifiers, and a predicate consisting of optional negation plus either a named operator/argument or an implicit `rx` pattern. Presence of the `chain` action determines the current AST chain flag.

Generated parser locations are byte offsets. `SourceId` is carried into `Span`; spans are half-open ranges into the caller's original byte input. Directive, target, operator, and action spans are retained, and nested token locations account for quoted field delimiters. Parse and lex failures become `EngineError` values with source spans rather than printed diagnostics. Error wording and exact offsets are not asserted to match the reference implementation.

The semantic adapters currently strip outer quoting where appropriate, handle a limited set of escaped quote and line-continuation cases, map unprefixed operator patterns to `rx`, and preserve raw action argument spelling alongside cooked values. These transformations are local implementation choices, not a claim to reproduce every reference scanner context.

## Limitations, dialect gaps, and tests

This frontend is an incremental subset, not a full ModSecurity v3.0.17 dialect implementation. In particular, current grammar variants for `SecRuleUpdate*` accept one rule identifier, there is no Include/source-stack grammar or cross-file lexical context, and many directives are represented generically rather than validated with their reference-specific operands. The current flat field tokenization does not model the reference scanner's many context states, macro return stack, all runtime-string boundaries, dynamic selectors, all action/setvar forms, all quote/escape parity, or all context-sensitive comments and continuations. Empty-input/EOF behavior, partial load effects, and include-boundary behavior require explicit loader integration and differential tests; they must not be inferred from this standalone parser. Unsupported or not-yet-implemented syntax must not be described as equivalent or silently accepted as valid executable rules.

Existing parser tests in `src/seclang/mod.rs` cover a continued rule and chain/action spans, nested separators and non-UTF-8 bytes, and located errors for selected malformed inputs. They are local unit tests of this implementation only. The generator feasibility evidence separately reports 11 synthetic token fixtures for its research grammar; those fixtures are not tests of the present production parser or a compatibility suite. Required future work includes source-to-AST/load comparisons against unmodified v3.0.17 for directives, quoting/escaping, macros, selectors, continuations, CRLF, EOF, includes, malformed rules, and binary boundaries, plus observable execution comparisons. Passing the current tests does not imply complete grammar coverage or equivalence.
