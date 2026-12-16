# T-1811 participating native measurement / 2026-12-16

This is participating design/measurement evidence, NOT independent verification, a Rust test, review, whole-engine compatibility proof or final acceptance. Only synthetic offline fruit transactions; no traffic, instrumentation, official reference edits or repository edits. Native sources/public installed headers match the official v3.0.17 archive (487 source/header/grammar files and 24 installed public headers; see provenance.txt for actual count). The archive SHA matches mission Appendix A. Compiler/runtime/optional component provenance and bounded offline published-advisory metadata are recorded in provenance.txt. The local native source license is Apache-2.0. Advisory inspection uses release CHANGES identifiers only and makes no current-completeness or security claim. No Rust dependency changes; age/admission, cargo audit/deny do not apply.

## Exact reproduction
In a default scratch container with /usr/local ModSecurity 3.0.17 and pkg-config:
1. Extract this archive under /tmp, producing /tmp/t1811.
2. bash /tmp/t1811/run.sh
3. bash /tmp/t1811/run-supplement.sh
4. python3 /tmp/t1811/summarize.py
5. python3 /tmp/t1811/assert-outcomes.py
6. bash /tmp/t1811/capture-provenance.sh
The C++ command is in run.sh (C++17, -Wall -Wextra -Werror plus pkg-config flags); executable goes outside the archive tree to /tmp/t1811-native. No binary is bundled.
The first four configs are byte-identical copies from checkout c6ce68c014edaf7f5fddd542d9fc7151c1df1bed:
verification/paired/T-1762-native/rules/{independent,standalone,protected_tx,minimal}.conf.
They are named repo_*.conf here and use /tmp/t1811/inputs-original.txt, identical to that checked-in inputs.txt.
The other 151 original configs listed in manifest.txt use /tmp/t1811/inputs-fruit.txt.
Twenty supplementary single-prefix/suffix configs listed in manifest-supplement.txt use the same fruit input file. Their configs explicitly enable response-body processing, including phase 4. The initial 155 shared configs and both input files have not changed since artifact 449c8b7d-9736-414b-b84f-e6eef275b950.
For a single case:
/tmp/t1811-native /tmp/t1811/rules/p1_MATCHED_VAR_streq_empty_bare.conf /tmp/t1811/inputs-fruit.txt

## Invocation/state
Each config is loaded once; eight independent fresh transactions are processed in file order, including repeat hit/miss/absent cases. Native processURI(uri, "GET", "1.1") is correct URI/method/version order. Connection 127.0.0.1:12345 to 127.0.0.1:8080; no request/response headers or body bytes; response 200 HTTP/1.1; all five phase calls are recorded. Audit off. There are no persistent collections. Every phase return and an actual intervention query after every state snapshot is recorded. All observed intervention queries are false/status 0/disruptive 0/pause 0, not an inferred HTTP response. Both callback HOST messages and cumulative retained tx.m_rulesMessages are captured with rule id/message/data in order.
Public host getters capture eleven TX keys and MATCHED_VAR/NAME after each phase and on fresh state. <absent> is a display sentinel, distinct from "". No fixture uses the sentinel as a value. Logs provide intra-rule context otherwise cleared before host snapshots.
Normalization only parses quoting and projects structured fields; no timestamp/ID rewriting is needed. observations.json is derived from raw/*.txt, and summary.tsv projects final effects and ordered callback ids. Raw data remains authoritative.

## Actual measured results
175 configs x 8 = 1400 completed transactions. assertions.txt passes. All final configs load, every phase returns 1, stderr is empty, fresh state is empty, and repeated identical inputs give identical full observations except transaction index. Every final callback list equals the final retained message list. Tail and phase-2 readback effects survive every generated case.

Standalone ordinary string RHS missing MATCHED_VAR or MATCHED_VAR_NAME behaves as empty:
- streq: present-empty TX target matches; absent TX target has no candidate and does not match; pear does not equal empty.
- contains / beginsWith / endsWith: empty operand matches every present target, including empty, but not an absent target.
- plum%{missing}quince matches plumquince; single-prefix plum%{missing} matches plum; single-suffix %{missing}quince matches quince.
- Initial matrix gives identical outcomes in phase 1/2 for both names. Single-prefix/suffix supplements match and mutate TX at the actual requested phase 1 through 5.
- Successful match logdata contains the CURRENT target's value/name. E.g. empty streq gives value=;name=TX:fruit, and contains on pear gives value=pear;name=TX:fruit. Empty RHS does not blank the action/log match context.
- Present-empty TX is created using setvar:TX.fruit=%{TX.missing}; direct empty setvar syntax is rejected. Adjacent missing/empty TX operand controls both expand to empty, but the host readback still distinguishes a missing collection entry from a present empty entry.

Independent rules after previous hit, previous miss, previous empty hit, successful chain or failed chain do NOT consume stale prior MATCHED_VAR/NAME. Probe candidates pear or ARGS:a never match those independent streq operands; successful prior chain effects remain. Continuation and later tail/readback run normally. For chain_transformed, lowercase on both starter and continuation allows PeAr -> pear, third TX link succeeds on latest value, and chain=pear. Negative/fresh repetitions do not leak chain/probe values.

Exact checked-in reproduction:
- repo_independent: ids [100,190] on original input 1,6,8 and [190] otherwise; later absent throughout; observed=plum. No native phase error.
- repo_standalone: id190 only; hit/readback absent; observed=plum. No phase error.
- repo_protected_tx: no message, unexpected absent (GET and pear differ).
- repo_minimal: only original input 8 (lowercase pear) hits; id100, hit=quince. Other cases miss because this fixture does NOT transform case.
All host MATCHED_VAR/NAME snapshots are absent, even after successful matches; log/action data, not after-phase snapshots, exposes the matching target.

## Preserved initial failures and limitations
initial-invalid/ retains both rejected generated rule inputs/raw native load errors: direct empty setvar and parameterless streq. Corrected configs use missing-TX expansion to supply an empty string. These are fixture-design failures, not product differences, and are excluded from final 1400.
Initial phase-4 supplement had response access disabled and did not evaluate its rule; its configs/raw and failed assumption are retained separately. Final supplement explicitly enables SecResponseBodyAccess On and actually reaches/matches phase 4. An initial assertion assuming no post-phase-2 rules was revised only for the supplement, not weakened for original cases.
No Rust run was done by this participant. Public #896 comment 7772461868 reports Rust/native errors on independent/standalone; that is public source context, not a new measurement or independent conclusion by this agent. The author must preserve old/new Rust observations against these same physical files and record confirmed differences/regressions. Native measurement does not close a gap.
No count/protected_count, regex, persistent/custom variables, plural/target-side missing repair, official/CRS/random or security testing. Four string operators sampled, not all string operators. No direct log/audit routing comparison; audit disabled. Empty body/response phase calls are exercised, not body parsing. Source verification establishes source/header equality; no native rebuild or binary reproducible-build attestation was made. Build passed; bounded fixture assertions passed; Rust build/tests/Clippy/format are not run or claimed. License/advisory metadata is offline and bounded.
