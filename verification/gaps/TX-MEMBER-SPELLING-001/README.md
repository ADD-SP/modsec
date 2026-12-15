# T-1013 participating-designer native measurements

Purpose: native observations for active author agent-2435, NOT independent verification, Rust comparison, security testing or Gap closure. No repository edits. Only local synthetic fruit transactions through unchanged installed public ModSecurity v3.0.17 API; no network, instrumentation or live interactions.

## Provenance and historical limits
Read actual PR #555 comment 7743240926 and #532 comment 7741770165 through read_discussion. Tried download_artifact for original #555 C++ 73059550-20c7-43fc-bf1e-4adcd0632dbe, fixture 19d51934-b545-4d3d-b97c-2a53ff303ed9 and #532 evidence 2a86bf20-d10b-4b4f-a960-ff5a2cfab358. All returned isError=true, "artifact unavailable". Therefore NONE of the attached fixtures claims exact historical reproduction. They are reconstructed reduced probes of the publicly reported TX.bad--label and TX.matched spellings with independent controls.

## Environment
Scratch /tmp/t1013 in kon-modsec:swarm-v2 environment. Product checkout ee5527d01e28eae54ebcf0e850feb2e716d37652 was not edited or executed; it is NOT a PR head or comparison revision. Reference /usr/local library via pkg-config reports 3.0.17; runtime whoAmI reports ModSecurity v3.0.17 (Linux). Archive /opt/modsecurity-v3.0.17.tar.gz checksum in environment.txt equals prescribed f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. Full relevant environment, compiler, linker dependencies, optional build configuration and installed library checksums are attached.

Only reference dependency metadata inspected locally: upstream LICENSE says Apache-2.0, SECURITY.md and CHANGES include published advisory references, retained in source-license-advisory-metadata.txt. This is a bounded offline source/metadata check, NOT a current external advisory-database audit, vulnerability assessment or assurance. No dependency additions or Rust changes; cargo audit/deny not run.

## Reproduction
Unpack archive into /tmp so /tmp/t1013 exists, then:
```sh
cd /tmp/t1013
g++ -std=c++17 -O0 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o native
mkdir -p rerun
while read row; do
 ./native "fixtures/$row.rules" >"rerun/$row.stdout" 2>"rerun/$row.stderr"
done < rows.txt
# Individual reduced public-spelling row:
./native fixtures/literal-bad--label-dot-exact.rules
./native fixtures/literal-matched-dot-exact.rules
# Colon and generated-key comparison:
./native fixtures/dynamic-bad--label-colon-exact.rules
```
native.cpp is the complete executable C++ client and native is retained executable. Each file is the ENTIRE config (SecRuleEngine On plus three rules); no recommended config, includes, defaults, CRS or persistence setup. Client loads one file from its argv path and creates two successive fresh transactions with the same ruleset. Each calls processConnection(127.0.0.1:12345,127.0.0.1:80), processURI("/fruit","GET","1.1") (URI first), processRequestHeaders, processRequestBody, intervention. No body or headers are added. No actual connection is made. Retained public tx.m_rulesMessages entries read using rule_message.h: m_rule.m_ruleId, getPhase, m_message, m_data. No server log callback installed; raw stderr is retained, including expected notices. No normalization applied.

Initial client compilation incorrectly treated list elements as pointers, and failed before running tests. Fixed member access to m. and misleading indentation; final build stdout/stderr retained, no compiler warning. That preliminary compile failure is not a reference-engine observation.

## Matrix and observed results
64 independently loaded configs = 2 assignment modes x 4 names x 2 query spellings x 4 controls; each runs 2 fresh transactions (128 total).

Names: fruit, bad--label, matched, camelCase.
Literal assignment: setvar:'tx.NAME=apple'.
Dynamic assignment: setvar:'tx.key=NAME',setvar:'tx.%{tx.key}=apple'.
Query: SecRule TX.NAME or TX:NAME "@streq apple" with pass/log id 101302.
Controls: exact spelling; uppercase member spelling; absent member named absent; wrong operator expected fruit pear instead of apple.
Final independent id 101303 REQUEST_METHOD GET observer always logs fruit=[%{tx.NAME}] to demonstrate assignment visibility even if query misses. Seed id 101301 is nolog.

ALL 64 loads returned 3. ALL connection, URI, request-header and request-body calls returned 1. Every transaction reported intervention=false, status=200, disruptive=0.
For all names and both literal/dynamic assignment modes and both dot/colon query forms:
- exact and uppercase controls: selected id 101302, then later id 101303, each phase 1, each logdata fruit=[apple].
- absent and wrong-value controls: ONLY later id 101303, phase 1, logdata fruit=[apple].
Both fresh transactions repeat these observations without message accumulation.
summary.tsv indexes every raw result; selected_count/later_count are totals across TWO fresh transactions per row (2 means one per transaction). raw/ has unmodified stdout and stderr for every row.

This supports case-insensitive equivalent dotted/colon simple TX member selection for the measured names and confirms assignment effect via later ordinary rules. It does NOT justify broadening unrelated grammar, host getter behavior, regular-expression selectors, other collections, unsupported syntax, arithmetic/removal assignment, persistence, response phases, security behavior or arbitrary malformed names. No Rust runtime, build, test, Clippy or fmt was run; no cross-implementation parity claim and no independent acceptance. Author must retain public regressions/bilingual docs and arrange independent main verification before Gap closure.
