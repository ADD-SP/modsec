# T-1763 participating native measurements

Scope: participating design/author evidence, **not independent verification**. Re-read public #864 comment 7767166715 and #881 comment 7767467273. Measure residual 3 with ordinary non-chain SecRule as the primary rule, not SecAction. The unchanged installed public C++ API reports ModSecurity v3.0.17 (Linux), pkg-config 3.0.17. Only offline synthetic fruit-labelled pass/log fixtures; no network/traffic, security testing, intervention calls, source modification or instrumentation. The downstream SecActions are the original public readback witnesses, not the primary subject.

## Reproduce and pair

Extract the archive under `/tmp`, producing `/tmp/T-1763-native`. Run:

```
bash /tmp/T-1763-native/reproduce.sh
```

The script compiles `native.cpp` with `c++ -std=c++17 -Wall -Wextra -Werror` and pkg-config's modsecurity flags, and runs all physical `fixtures/*.conf` with `/tmp/T-1763-native/inputs.tsv`; new outputs are in `raw-replay`. Original raw outputs are in `raw`. Compare raw vs replay with `diff -ru raw raw-replay`. The fixture generator is preserved for provenance, but pairing must use the SAME extracted physical configs/input, not regenerate per consumer. Rust author must run native and Rust on these identical paths in the author's scratch and preserve the Rust consumer source and before/after results separately. This report claims only my native runs; no Rust result is inferred here.

Each config is loaded once and reused for ordered fresh transactions: PATCH X-Fruit=kumquat; PATCH medlar; PATCH without X-Fruit; GET kumquat. `processURI("/orchard", method, "1.1")` uses URI THEN method THEN version. Connection is loopback 127.0.0.1:18740 to 127.0.0.1:80, Host orchard.local, then optional X-Fruit, no body bytes; response 200 HTTP/1.1, Content-Type text/plain. Request headers, request body, response headers, response body, logging called once in order. The client includes a plain REQUEST_METHOD PATCH guard control to check method order independently of header guards. All initial tracked TX members are absent. Request/response body access is left at identical default configuration; no implication of body-rule evaluation is made.

Observations: retained public `tx.m_rulesMessages` uses `m_rule.m_ruleId`, `m_message`, `m_data`; `getPhase()` records phase. Actual public structured server-log callback captured independently, not inferred from retained messages. Callback context is alive through transaction destruction; records are copied to owned strings. TX `resolveFirst` distinguishes missing vs present-empty at initial, phase1, phase3 and final. All text is losslessly hex-encoded, presence is never collapsed. Retained/callback output printed in separate channels preserves complete order within each channel (no cross-channel timing claim).

## Actual measured outcome

18 configs, 72 fresh transactions; all accepted; all 360 phase returns 1; all process exits 0, empty runtime stderr. 244 retained records and 244 actual delivered callbacks; complete ordered retained and callback projections equal for every transaction. `summary.tsv` records direct phase-1 copy presence/value; raw files retain all reads/events.

Both lowercase aliases RULE:logdata and RULE.logdata have the same measured outcomes:

- `exact-public-*`: exact public kumquat header-guarded primary logdata `%{TX.absent}` and `setvar:TX.copy=%{RULE...logdata}`. On kumquat, copy becomes **present-empty**, primary 917419 retains/delivers kumquat with empty data; phase1 917420 tamarillo and phase3 917421 salak both retain/deliver empty data; phase3 presence witness 917422 soursop fires. On medlar/absent-header misses, copy stays absent; 917419 and 917422 do not fire; unconditional downstream records still appear empty. GET kumquat hits the header rule too, proving this is not a method restriction.
- `missing-*` adds before/after actions: on hit, before=plum, copy present-empty, after=rambutan; misses leave all three absent. Completion and phase3 readback survive, not merely a primary log record.
- `empty-*`: preceding ordinary PATCH rule creates fruit present-empty via missing-TX expansion; kumquat hit creates copy present-empty. Fruit presence is directly measured, distinguishing this from the missing case. No leakage into fresh GET.
- `present-*`: preceding PATCH rule sets fruit=medlar; hit copy and primary/downstream data are medlar. On GET kumquat, initializer misses, so copy is present-empty, not medlar.
- `surround-missing-*`: hit copy and primary/downstream data `salaktamarillo`; `surround-present-*`: PATCH kumquat yields `salakmedlartamarillo`, GET kumquat yields `salaktamarillo`.
- `ordered-*`: primary first assigns fruit=pear before copying a `%{TX.fruit}` declaration, then assigns after=rambutan. Actual copy and primary/downstream data are pear; after remains rambutan. Header misses leave fruit/copy/after absent. This records observed action effects without proposing any action reordering change.
- `method-missing-*`: plain REQUEST_METHOD PATCH primary fires for ALL THREE PATCH inputs regardless of header and creates present-empty copy. GET misses and leaves copy absent. Direct method guard demonstrates correct processURI argument order.

Separate case-sensitivity residual: `case-control-*` copies RULE:LOGDATA / RULE.LOGDATA with fruit=medlar. Primary retained/callback data remains medlar, but copy is **present-empty**, so downstream data is empty. This must NOT justify broad case folding or alter the lowercase-only repair scope. It is not a failure of missing-TX interpolation itself.

## Provenance and limitations

`provenance.txt` records only allowlisted versions/settings/paths/linkage/hashes, component macros, local source license and known advisory identifiers from installed release CHANGES. Appendix-A release tar SHA256 is f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. Native library SHA256 is recorded. Source Apache-2.0 license and SECURITY.md were read; upstream CHANGES' published GHSA/CVE identifiers checked as local source advisory metadata, not researched/tested. This is NOT a fresh exhaustive advisory audit, dependency admission or production-clearance statement. No Rust dependency/lock changes here; cargo audit/deny optional, not run. No environment/cache/credential dumps. No production libmodsecurity integration.

Native build check passed with warnings denied. Initial build used incorrectly class-qualified RuleMessageLogProperty and failed; corrected to namespace-qualified public enum and rebuilt successfully, then all cases ran. The initial packaging attempt had misplaced tar --exclude and is superseded by final archive with no executable. `build.stderr` is the successful final build output. No Rust build/tests/Clippy/fmt performed by this native-only participant; no official/CRS/random/performance/audit-sink checks. No unsafe reachability assessment of unobserved Rust modifications is possible from this native report; author must assess actual changed callers under §6.4. No generic missing-variable, absent MATCHED_VAR, unknown/malformed, extension-registration, default-log or unsupported nesting semantics are claimed changed or validated.
