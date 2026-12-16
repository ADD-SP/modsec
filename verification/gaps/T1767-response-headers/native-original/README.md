# T-1767 participating native observations (not independent verification)

Observed by agent-4225 on 2026-12-16, approximately 11:30–11:37 UTC, using unchanged local ModSecurity v3.0.17 public C++ API only. No repository edits, instrumentation, network interactions, security testing, protocol/body probes, or production dependencies. Ordinary synthetic fruit fixtures; all matching actions pass/log. Public source provenance: official /opt/modsecurity-v3.0.17.tar.gz SHA-256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. Upstream https://github.com/owasp-modsecurity/ModSecurity/tree/v3.0.17; public sources /opt/modsecurity-3.0.17/src/transaction.cc and src/variables/response_headers{,_names}.h. Retained excerpts and Apache-2.0 license included. Known published advisory references were read from the locally shipped v3.0.17 CHANGES and retained in published-release-advisories.txt; this is not an exhaustive current advisory audit and no advisory behavior was tested.

## Reproduce

In the reference kon-modsec:swarm-v2 image with /usr/local libmodsecurity 3.0.17 installed, extract to a scratch directory and execute `sh reproduce.sh`. Exact standalone source client.cc, exact fixture rules.conf and generator generate.py are included. Commands use pkg-config include/library configuration; binary is temporary /tmp/t1767-native-client and is not retained in dossier. environment.txt records only allowlisted compiler/Python/library versions, resolved relevant libraries, optional-component build defines, date and source digest. Client outputs runtime whoAmI. No Rust build/test/Clippy/fmt steps: this task is native observation only. Rust before/after results and permanent repository integration belong to the paired author, agent-4222.

Rules: SecRuleEngine On; SecRequestBodyAccess On; SecResponseBodyAccess Off; SecAuditEngine Off. No request or response bodies are supplied. processConnection uses loopback address labels only, no socket is created. processURI is called with URI `/fruit`, method `GET`, version `1.1` in that order. processResponseHeaders(200,"1.1") advances to phase3 but neither scalar is probed. One ruleset is reused for nine fresh native Transaction instances in the recorded order.

## Expected and actual scope

Each phase1/2/3 independently discriminates RESPONSE_HEADERS and RESPONSE_HEADERS_NAMES total count and X-Note named count (0..3), ordinary value/name multiMatch order, separate apple/pear/empty predicates, named copy into TX and later readback. Callback observations are compared exactly against final public tx.m_rulesMessages retained order, rule ID, m_message and m_data. normalize.py validates 27 phase snapshots, all62 operation returns, exact collection sequences, current/past TX copies, and callback/retained equality; normalized.json retains every ordered message alongside compact semantic fields. raw.txt is unnormalized public output; no dynamic output normalization was needed (context is a client fixture label, not an engine transaction identifier).

Observed count pairs (total/named; names counts identical):
- pre: three entries before p1: (3/2,3/2,3/2).
- between: same attachment after p1 before p2: (0/0,3/2,3/2).
- late: same attachment after p2 before p3: (0/0,0/0,3/2).
- missing and fresh: no response attachments: all0/0 and no ordinary values/names/copies.
- empty: X-Note empty before p1: all1/1, one empty ordinary value, X-Note ordinary name; empty TX copies exist and read back.
- single: X-Note apple before p1: all1/1, apple/name present, TX copies apple.
- incremental: apple before p1, pear and Content-Type plum before p2: (1/1,3/2,3/2); earlier copy1 remains apple.
- interleaved: X-Note apple, Content-Type plum, X-Note pear before p1: all3/2.

For full attachment (both contiguous and interleaved duplicate input), actual ordinary multiMatch values are apple,pear,plum; names X-Note,X-Note,Content-Type. Thus within-key duplicate ordering is preserved, but this observed output is NOT global insertion order for interleaved keys. Single ordinary named copy takes apple (first X-Note); p3 readback confirms earlier copies unchanged. No messages are retroactively added for prior phases.

## Diagnostic history and limits

Initial strict C++ build failed only -Wmisleading-indentation; braces fixed before successful strict build (initial stderr retained). Initial rules with empty `@streq ` were rejected by native parser; raw load rejection and exact rules are retained. Accepted empty-value predicate is `@rx ^$`. An initial configuration SecRequestBodyAccess Off returned1 from processRequestBody but did not evaluate phase2; exact body-off rules/raw retained. Final On configuration genuinely executes phase2 (explicit rule9822xx messages). These adapter corrections must not be conflated with an engine discrepancy.

Only current ordinary collection attachment timing was measured. No claim concerning other keys/case permutations, regex selectors, removals, exclusions, invalid lifecycle ordering, threading/lifetimes, non-text bytes, scalar visibility, phase4+, callbacks beyond these snapshots, or unrelated rule/tag/ById behavior. Rust lifetime/thread and safe API behavior require author-side tests and independent review; no §6.4 Safety conclusion is made here. Do not close a Gap or infer broad compatibility from these participating observations. Native before-vs-after-attachment is recorded, not Rust before/after repair. This source-only dossier intentionally contains no compiled executable.
