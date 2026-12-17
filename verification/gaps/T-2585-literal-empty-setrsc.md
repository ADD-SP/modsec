# T-2585: terminal `setrsc:` predicate framing

- **Category:** semantic/admission difference.
- **Status:** repair authored; independent exact-head review/reverification pending. Not closed.
- **Scope:** ordinary synthetic in-memory RESOURCE labels, pass/log actions, generated PEG grammar. No other actions, mappings, persistent storage, or security workflows.
- **Discovered endpoint:** public #1156 comment 7808259881 measured `4f5d503f477e603a6f77f0065b8af0663b5e4b65`; this task's prior rejection regression was committed at `a528e3ede0fae278a902f6ae76eda01d539afa25`, actual fork `8c79a8a8de88367c51cfaf3b90aae293eb56901a`.

## Reconciliation and cause

The earlier task probe and its rejection result remain valid for its described context: literal `setrsc:` last in an action list **followed by another rule**. They did not justify a universal rejection assertion. Review #1244/6401113181 correctly blocked that inference. The old rejection assertion is replaced, not simply removed: permanent tests require rejection with no terminal predicate bytes, comma/log adjacency, and following SecAction/SecRule, while testing accepted terminal contexts separately.

Fresh shared configurations and separately source-built public clients are in `verification/T2585/`. On unmodified local v3.0.17:

| Same syntax on SecAction and matching SecRule | Actual native outcome |
| --- | --- |
| Terminal `setrsc:` with no bytes after outer quote | rejected |
| Terminal `setrsc:` with LF / CRLF | accepted; selected label bytes `0a` / `0d0a`, **not an empty key** |
| Terminal quote followed by horizontal padding, with or without LF | accepted; padding and terminator are the selected label |
| Terminal quote followed by two LFs | accepted; both LFs are label bytes |
| Terminal quote followed by a plain comment, garden word or unquoted `SecRuleEngine On` line | accepted; all remaining physical text is selected label text, not another statement |
| `setrsc:,log` or `setrsc:, log` | rejected |
| Last action followed by a new SecRule, adjacent SecAction, blank-separated SecAction, or comment-separated SecAction | rejected |
| Quoted-empty `setrsc:''` or argumentless `setrsc` followed by log | rejected |
| Named GardenTray, missing TX, computed-empty TX | accepted; named and zero-length computed labels remain distinct |

Native released source explains the boundary without instrumentation: `src/parser/seclang-scanner.ll`'s EXPECTING_ACTION_PREDICATE treats the outer closing double quote as an **opening predicate quote**; following physical bytes become runtime-string text. `run_time_string` in `seclang-parser.yy` requires text or a variable. `src/actions/set_rsc.cc` selects those bytes without trimming. Thus the reported admission residual is real, but admission alone does not prove an empty selected key. We do not claim access to, or byte-identical reconstruction of, the historical fixture. The new ordinary paired contexts explain why acceptance and rejection can both be observed; the old public raw results remain retained at their original reference.

## Repair and regression boundary

A generated action grammar production recognizes only a final unquoted `setrsc:` after complete actions. The loader reuses existing physical-EOF provenance checks and lowers the actual predicate bytes to an ordinary quoted resource argument. For in-memory source, plain trailing text (including apparent comments and unquoted directive words) belongs to this predicate through EOF, and must not be processed again as declarations. This additional boundary was confirmed after review 6401257259; eight new paired fixtures distinguish accepted plain suffixes from a comment followed by a quoted SecAction. The generated suffix production deliberately excludes quotes, backslashes, macro percent signs and NUL; their general terminal-suffix handling remains outside this partial repair. Existing include-origin handling stays restricted to physical line-ending framing. Runtime collection semantics, quote-empty/argumentless validation, other mappings/actions, and computed-empty expansion are unchanged. No dependency, unsafe function/block/impl, FFI wrapper, or indirectly affected §6.4 object was introduced or changed.

`collection_state::setrsc` has six permanent individually selectable tests covering ordinary, boundary, and rejection behavior. The terminal regression reuses a ruleset for GET/POST/GET, checks the selected bytes and later phase-2 RESOURCE match/logdata, and distinguishes conditional SecRule from unconditional SecAction. Existing missing-TX/named readback and equals-in-label regressions remain. The new test's original blanket rejection assumption was corrected on empirical evidence, not weakened.

The final author paired run covers **42 configurations**, one fresh process per engine/configuration, 3 ordered transactions per admitted configuration, phases 1 and 2. Admission, selected RESOURCE bytes and ordered public rule-ID/message/logdata agree. Native phase results and Rust typed results are separately asserted. Per-configuration isolation avoids native process-global in-memory collection carryover between configurations. Earlier exploratory multi-configuration observations are not used as paired acceptance evidence.

Reproduction: `bash verification/T2585/reproduce.sh NEW_OUTPUT_DIRECTORY` from the exact checkout. Complete shared inputs, native C++17 source and Rust high-level source are checked in. Raw outputs, commands, versions, configuration and limits are retained in the PR's author evidence artifact; exact-head build/tests/Clippy/fmt results are reported separately there. The original a528e3e test/fmt receipts are historical, not evidence for the repaired head.

## Limits and follow-up

Finite author self-test, not independent verification or universal compatibility. No workspace suite, detector/security test execution, official/CRS/random acceptance, audit/error-sink parity, response phases, includes, persistence, restart or concurrency claim. Include provenance is reused but not newly exercised. An exploratory nonterminal whitespace-only predicate selects a space in native; this repair intentionally does not change ordinary whitespace argument lowering, and that adjacent scope remains unverified/unrepaired. No broader empty-key admission is asserted.

## Incremental review evidence

At `ddb595390bb5955795d55695b02430dfd4928455`, job `job-0000000000004645` passed the affected locked library build, six selected setrsc tests, three selected ordinary resource regressions, §2.1, nightly fmt, all-target Clippy and the then-current 34 paired configurations. Checks artifact: `0fbb2474-f6ac-4543-841c-957ac9680a4b`; raw ordinary pair evidence: `5afdd87f-1e27-425b-9f42-059cbef3a2e2`. Those are evidence for that exact earlier head only, not a clean-build receipt for the incremental plain-suffix change.

Review 6401257259 correctly requested comment/token boundary evidence. Fresh ordinary public-client comparisons showed native accepts `\n# garden\n`, `\ngarden\n`, and `\nSecRuleEngine On\n` as selected label bytes, while the earlier recovery rejected them. The incremental fix extends only RESOURCE terminal predicates in in-memory source and adds permanent label/readback/isolation assertions. Comment-separated quoted SecAction still rejects on both engines. The paired harness now uses a fresh output directory, explicit 42-case/24-accepted manifest, one positive native load record per accepted case, three RESOURCE/phase records, and a known garden message assertion where applicable. It does not infer success from two empty outputs. Follow-up exact-head evidence and independent review are recorded on PR #1244.
