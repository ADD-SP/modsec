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
| `setrsc:,log` or `setrsc:, log` | rejected |
| Last action followed by a new SecRule, adjacent SecAction, or blank-separated SecAction | rejected |
| Quoted-empty `setrsc:''` or argumentless `setrsc` followed by log | rejected |
| Named GardenTray, missing TX, computed-empty TX | accepted; named and zero-length computed labels remain distinct |

Native released source explains the boundary without instrumentation: `src/parser/seclang-scanner.ll`'s EXPECTING_ACTION_PREDICATE treats the outer closing double quote as an **opening predicate quote**; following physical bytes become runtime-string text. `run_time_string` in `seclang-parser.yy` requires text or a variable. `src/actions/set_rsc.cc` selects those bytes without trimming. Thus the reported admission residual is real, but admission alone does not prove an empty selected key. We do not claim access to, or byte-identical reconstruction of, the historical fixture. The new ordinary paired contexts explain why acceptance and rejection can both be observed; the old public raw results remain retained at their original reference.

## Repair and regression boundary

A generated action grammar production recognizes only a final unquoted `setrsc:` after complete actions. The loader reuses existing physical-EOF provenance checks and lowers the actual predicate bytes to an ordinary quoted resource argument. Runtime collection semantics, quote-empty/argumentless validation, other mappings/actions, and computed-empty expansion are unchanged. No dependency, unsafe function/block/impl, FFI wrapper, or indirectly affected §6.4 object was introduced or changed.

`collection_state::setrsc` has six permanent individually selectable tests covering ordinary, boundary, and rejection behavior. The terminal regression reuses a ruleset for GET/POST/GET, checks the selected bytes and later phase-2 RESOURCE match/logdata, and distinguishes conditional SecRule from unconditional SecAction. Existing missing-TX/named readback and equals-in-label regressions remain. The new test's original blanket rejection assumption was corrected on empirical evidence, not weakened.

The final author paired run covers **34 configurations**, one fresh process per engine/configuration, 3 ordered transactions per admitted configuration, phases 1 and 2. Admission, selected RESOURCE bytes and ordered public rule-ID/message/logdata agree. Native phase results and Rust typed results are separately asserted. Per-configuration isolation avoids native process-global in-memory collection carryover between configurations. Earlier exploratory multi-configuration observations are not used as paired acceptance evidence.

Reproduction: `bash verification/T2585/reproduce.sh NEW_OUTPUT_DIRECTORY` from the exact checkout. Complete shared inputs, native C++17 source and Rust high-level source are checked in. Raw outputs, commands, versions, configuration and limits are retained in the PR's author evidence artifact; exact-head build/tests/Clippy/fmt results are reported separately there. The original a528e3e test/fmt receipts are historical, not evidence for the repaired head.

## Limits and follow-up

Finite author self-test, not independent verification or universal compatibility. No workspace suite, detector/security test execution, official/CRS/random acceptance, audit/error-sink parity, response phases, includes, persistence, restart or concurrency claim. Include provenance is reused but not newly exercised. An exploratory nonterminal whitespace-only predicate selects a space in native; this repair intentionally does not change ordinary whitespace argument lowering, and that adjacent scope remains unverified/unrepaired. No broader empty-key admission is asserted.
