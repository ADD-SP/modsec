# Compatibility gaps

- [T-3357-diagnostic-audit-observables](T-3357-diagnostic-audit-observables.md) — public ordinary log records, bounded debug observations, and selected audit serializers exist, but full native error/debug streams and audit file lifecycle semantics remain open.

- [LOAD-MILESTONE-C9982818](LOAD-MILESTONE-C9982818.md) — load-only profile observation; effective-profile identity/completeness, semantic coverage and startup/applicability remain pending. This is not a §2.2 switch claim.

- [T942-cookie-format-numeric](T942-cookie-format-numeric.md) — bounded public v3.0.17 numeric `SecCookieFormat` load outcomes and paired Rust regression.

- [HTML-ENTITY-ORDINARY-FRUIT-001](HTML-ENTITY-ORDINARY-FRUIT-001.md) — bounded named/numeric HTML entity observations on synthetic fruit labels; regression coverage added.
- [TRIM-FAMILY-001](TRIM-FAMILY-001.md) — default-C-locale vertical-tab trim semantics measured against the installed v3.0.17 public API; Rust edge behavior corrected and regressions added.

- [MATCHED-VAR-TARGET-001](MATCHED-VAR-TARGET-001.md) — native v3.0.17 and Rust do not match a subsequent `MATCHED_VAR` target in the measured ordinary-rule case; broader lifecycle semantics remain open.

This directory records reproducible behavior differences by stable identifier.

- [ENV-CROSS-TRANSACTION-SETENV-001](ENV-CROSS-TRANSACTION-SETENV-001.md) — confirmed T-3199 setenv-to-ENV cross-transaction persistence difference; open, phase-2 scope recorded.

- [CHAIN-QUERY-MULTIMATCH-001](CHAIN-QUERY-MULTIMATCH-001.md) — ordinary per-member metadata/TX and query-round correction pending independent review; existing bounded interior scope preserved, broader held exclusions remain open.

- [T-1727-early-response-content-type](T-1727-early-response-content-type.md) — early preloaded `RESPONSE_CONTENT_TYPE` scalar visibility; paired replay evidence pending.

- [SECRULE-OMITTED-CONTINUATION-001](SECRULE-OMITTED-CONTINUATION-001.md) — omitted-action chain continuation boundary; corrected implementation, exact-input independent recheck pending.

- [NAMED-PHASE-ALIASES-001](NAMED-PHASE-ALIASES-001.md) — named REQUEST/RESPONSE/LOGGING mappings have bounded ordinary-rule evidence; native SecDefaultAction slot selection is not established by the tested matching-phase or implicit-rule timing cases.
Evidence artifacts retain full raw inputs and results; this index distinguishes
engine behavior from verification-adapter faults.

- [SQL-HEX-DECODE-001](SQL-HEX-DECODE-001.md) — previously missing public `sqlHexDecode` mapping; implementation and ordinary synthetic regression evidence recorded, independent verification pending.

- [MULTIPART-TYPED-ERROR-001](MULTIPART-TYPED-ERROR-001.md) — one benign malformed multipart fixture has differing public Rust/native v3.0.17 outcomes; open.
- [MULTIPART-UNMATCHED-DEFAULT-001](MULTIPART-UNMATCHED-DEFAULT-001.md) — narrow ordinary-request default correction and evidence limits.

- [IP-001](IP-001.md) — SecAction IP write visible to later IP reader (open).
- [PCRE-LIMIT-001](PCRE-LIMIT-001.md) — PCRE match-limit directives: backend enforcement boundary (open).
- [ARGS-URLENCODED-PHASE2-001](ARGS-URLENCODED-PHASE2-001.md) — parsed form body arguments invisible to phase-2 `ARGS` rules (fixed; evidence and remaining scope recorded).
- [JSON-NATIVE-NAMES-001](JSON-NATIVE-NAMES-001.md) — nested JSON native effective argument names remain unverified; aggregate native value comparison and probe limitation recorded.
- [ARGS-NAMES-JSON-001](ARGS-NAMES-JSON-001.md) — tested scalar Rust/native JSON `ARGS_NAMES` selector behavior agrees (broader array, duplicate, and boundary/error cases remain open).
- [ACT-MESSAGE-VISIBILITY-001](ACT-MESSAGE-VISIBILITY-001.md) — SecAction tags without `msg` create no host-visible transaction message.
- [TX-MESSAGE-SNAPSHOT-001](TX-MESSAGE-SNAPSHOT-001.md) — ordinary SecRule messages observe same-rule TX writes; fix in PR #295, independent replay pending.
- [VERIF-UNIT-REPLAY-FRAMING](VERIF-UNIT-REPLAY-FRAMING.md): replay wire framing
  fault identified on merged #113; corrected follow-up is awaiting independent confirmation.
- [SETVAR-HEADER-DUPLICATE-001](SETVAR-HEADER-DUPLICATE-001.md): native macro lookup selects the last matching duplicate header; fix and independent re-verification pending.
- [VERIF-UTF8-FIXTURE-001](VERIF-UTF8-FIXTURE-001.md): five official
  `validateUtf8Encoding` fixture assertion discrepancies on #127; unresolved
  fixture/adapter/reference cause, not an established engine difference.
- [TRANSFORM-CMDLINE-CASE-001](TRANSFORM-CMDLINE-CASE-001.md) — case-insensitive built-in spelling dispatch; paired same-target synthetic comparison passed, broader transform compatibility remains unverified.
- [CHAIN-MEMBER-TRANSFORMS-001](CHAIN-MEMBER-TRANSFORMS-001.md) — heterogeneous chain-member transformation settings differ from native v3.0.17; local fix and synthetic evidence recorded, independent re-verification pending.
- [CHAIN-TX-ASSIGNMENT-001](CHAIN-TX-ASSIGNMENT-001.md) — chain member TX assignments execute at their successful member point; native public-API evidence and local regressions recorded, independent re-verification pending.
- [VERIF-RESPONSE-LABELS-001](VERIF-RESPONSE-LABELS-001.md) — withdrawn phase-comparison setups excluded; corrected narrow five-case synthetic response header/body evidence and limits recorded.
- [RESPONSE-CONTENT-TYPE-WS-001](RESPONSE-CONTENT-TYPE-WS-001.md) — phase-3 `RESPONSE_CONTENT_TYPE` projection trims token padding unlike the native comparison; corrected locally, independent confirmation pending.
- [XML-ARGS-LEAF-001](XML-ARGS-LEAF-001.md) — simple XML leaf argument path projection correction; paired native evidence and regression recorded, scope limited to ordinary XML text.
- [ARGS-KEYED-TX-ASSIGNMENT-001](ARGS-KEYED-TX-ASSIGNMENT-001.md) — combined keyed ARGS TX assignment source selection and native probe; Rust regression added.
- [GLOBAL-ASSIGNMENT-RHS-001](GLOBAL-ASSIGNMENT-RHS-001.md) — same-key GLOBAL RHS assignment references; native observation and Rust regression recorded, independent verification pending.

- [CONTAINS-WORD-BOUNDARY-001](CONTAINS-WORD-BOUNDARY-001.md) — ordinary ASCII label boundary classification aligned to observed v3.0.17 outcomes; independent re-verification pending.

- [MEMORY-INCLUDE-ORIGIN-001](MEMORY-INCLUDE-ORIGIN-001.md) — explicit caller-identified in-memory root with ordinary local Include; bounded participant-native and Rust physical-fixture observations.

- [MEMORY-INCLUDE-ORIGIN-001.zh-CN](MEMORY-INCLUDE-ORIGIN-001.zh-CN.md) — 显式来源的内存根配置及普通本地 Include；有限的参与者原生和 Rust 物理夹具观察。
- [TX-ASSIGNMENT-EXTRA-EQUALS-001](TX-ASSIGNMENT-EXTRA-EQUALS-001.md) — public v3.0.17 rejects an extra unquoted equals in ordinary TX literal RHS; Rust typed load rejection and colon controls recorded.
- [T-1716-count-multimatch](T-1716-count-multimatch.md) — ordered multiMatch effects for plain named ARGS_GET/ARGS_POST counts; bounded paired evidence, independent verification pending.
- [T-1716-count-multimatch.zh-CN](T-1716-count-multimatch.zh-CN.md) — 命名参数计数的有序 multiMatch 轮次；有界配对证据，待独立验证。
- [TX-ASSIGNMENT-ESCAPED-EQUALS-001](TX-ASSIGNMENT-ESCAPED-EQUALS-001.md) — ordinary interior and leading escaped-equals destination framing repaired by author; independent confirmation pending. Separate from unescaped-equals rejection. / 作者已修复普通内部及起始转义等号的目标边界；待独立复验，区别于未转义等号拒绝。
- [SECRULE-LOGDATA-INNER-QUOTE-001](SECRULE-LOGDATA-INNER-QUOTE-001/README.md) — ordinary SecRule single-quoted logdata retains inner double-quoted text; generated grammar correction and bounded paired fruit fixture, independent verification pending.
- [SCALAR-STANDALONE-MULTIMATCH-001](SCALAR-STANDALONE-MULTIMATCH-001.md) — standalone positive scalar URI successful round actions/captures/messages; local correction and permanent ordinary fruit controls, independent integrated confirmation pending.

- [T2525-001](T2525-001.json) — bare numeric metadata consumes physical source before a later quoted message; bounded admission repair, independent integrated verification pending.
- [T2525-002](T2525-002.json) — mixed numeric metadata projection repaired in T-2531; independent integrated verification pending.

- [T2531-001](T2531-001.json) — SecAction bare numeric source framing: consumed suffix/admission controls differ; open.

- [SECRULE-LABEL-INNER-QUOTE-001](SECRULE-LABEL-INNER-QUOTE-001/README.md) — single-quoted msg/tag retain literal double quotes and nested commas; corrected, independent verification pending.

- [ORDINARY-MULTIMATCH-MESSAGES-001](ORDINARY-MULTIMATCH-MESSAGES-001.json) — ordinary successful-round message multiplicity/context correction; pending independent recheck, original action spelling and unchanged-round suppression remain separate #1358 scope.

- [T-2999 independent recheck](T-2999-independent-recheck.md) — fixed-main bounded pass: library unit target passes; requested paired fixture/public API rechecks remain pending and no record was closed.
- [TX-REGEX-MULTIMEMBER-CAPTURE-001](TX-REGEX-MULTIMEMBER-CAPTURE-001.md) — ordinary positive regex-selected TX capture publishes the final matching member; paired v3.0.17 observations, permanent regression, baseline failure, and bounded scope recorded.
- [SAME-RULE-SETENV-SETVAR-ORDER-001](SAME-RULE-SETENV-SETVAR-ORDER-001.md) — ordered same-rule setenv/setvar expansion counterexample; implementation fixed, paired independent re-verification pending.
