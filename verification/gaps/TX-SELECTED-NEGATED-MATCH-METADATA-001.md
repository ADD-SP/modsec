# TX-SELECTED-NEGATED-MATCH-METADATA-001

- Category/status: semantic difference; fixed locally, awaiting independent v3.0.17 confirmation.
- First public evidence: integrated endpoint `c7590d2df0f80f98ca4b104f9f67f3ccbc018d8d`; public PR #981 comment 7782739259 (full reduced fixture and raw ordered observations).
- Scope: pattern-selected TX text comparisons. Public evidence records 50 ordered message/witness records agreeing except five successful negated selected rules whose logdata is `|` in Rust rather than `TX:fruit_rambutan|RAMBUTAN` in v3.0.17. Literal selector controls agree. Rule decisions and subsequent TX witnesses agree.
- Cause: metadata context was only retained for candidates where the underlying (pre-negation) operator matched. A successful negated selection with no such candidate therefore had no matched name/value context.
- Fix: for a successful negated selected TX selector with no positive candidate, retain the final nonmatching selected candidate as its match context. Candidate visitation, aggregate truth, and positive-candidate precedence remain unchanged.
- Permanent regression: `crates/modsec/tests/labels/tx_regex_numeric.rs::negated_regex_selected_tx_retains_the_last_candidate_match_context` covers two selected fruit candidates, metadata, matched-name assignment and a subsequent witness rule.
- Verification boundary: author-run before/after paired comparison against installed unmodified v3.0.17 is retained below. It is not independent confirmation; the record remains open pending independent review/confirmation.

## Related, distinct observations from the same finite paired report

These are deliberately separate stable cases: their trigger/observations are not interchangeable with the original successful-negation metadata defect. The current paired matrix and evidence are in `TX-SELECTED-MIXED-CANDIDATE-EVENTS-001/evidence/`; original T-1994 observations remain available in the public PR #988 discussion comment 7790959431.

### TX-SELECTED-CANDIDATE-ORDER-METADATA-001

- Category/status: semantic difference; open, not attributed to the predicate/action fix.
- Evidence: current paired replay `reversed` and six reversed `three_*` fixtures. Ordered-insertion controls agree; reversing seed insertion still yields 9 old-fixture or 27 three-value retained-data differences per fixture across three transactions. Data include logdata and downstream witnesses; event sequences agree. Current raw files and normalized matrix are under the linked evidence directory.
- Scope: measured candidate ordering/context differences when input insertion order reverses. Do not infer broader ordering behavior. Storage order was not changed.

### TX-SELECTED-MIXED-CANDIDATE-EVENTS-001

- Category/status: semantic difference; predicate/event and candidate-dependent action behavior locally repaired at `d8cae41c589cbabd4c8ca4abb543a5bda30a27cf`, awaiting independent confirmation.
- Evidence: original `mixed_last` and `mixed_first` fixtures now agree fully in paired observations. The 12 new static/dynamic three-value permutations verify that successful negation exposes nonmatching candidate context to both logdata and setvar/witness actions. See `TX-SELECTED-MIXED-CANDIDATE-EVENTS-001.md` and its evidence package.
- Scope: ordinary pattern-selected TX string negation over a non-empty candidate set. Reverse-insertion data differences are the separate candidate-order issue above; positive multi-match metadata remains separate below.

### TX-SELECTED-ABSENT-CANDIDATE-EVENT-001

- Category/status: semantic difference; locally repaired at `d8cae41c589cbabd4c8ca4abb543a5bda30a27cf`, awaiting independent confirmation.
- Evidence: original `absent` and new `three_absent` fixtures agree with native across three transactions; zero selected candidates emits no selected-negated event. Raw ordered data are retained in the evidence package.
- Scope: empty selected candidate set, distinct from successful negated evaluation over available candidates.

### TX-SELECTED-POSITIVE-MULTI-MATCH-METADATA-001

- Category/status: semantic difference; open, separately tracked and not modified by this predicate/action repair.
- Evidence: original `all_match` and new `three_all_equal` fixtures; each has three retained metadata differences. Raw ordered data are in the current evidence package.
- Scope: positive multi-candidate metadata only; not a negation case.
# Participating paired measurement, T-1994 / PR #988

This is supporting author measurement, NOT independent review or acceptance. No product edit, commit, PR write, instrumentation, intervention query, external request or official-suite execution was made.

## Identities and source

Before = actual task workspace.base `3ef2a0e814bbc7619d233ab61e79304bdee655d3`; after = `9b8606bf3cba71ef4ada145ba88ebeef27a4481d`. Each was checked out in a separate temporary shared-source clone of /workspace. The sole untracked source in each clone is the same public-API consumer example. Cargo.lock hashes and checkout/status results are retained in *-identity.txt. Original and minimal fixture bytes and original client source were extracted from full public PR #981 comment 7782739259 via read_discussion (all four discussion items, next_offset null), not from private artifacts. public-comment.md retains that full public record. original.conf is 5,640 bytes; minimal.conf is 780 bytes, identical to cited public inputs. regression.conf is the exact new test concat! rule string at after HEAD, not an approximation. See inputs.sha256.

## Actual execution, same conditions

Both source-built clients consume the same physical absolute *.conf path, loading the whole file once and reusing the ruleset across three fresh transactions. original/minimal use RAMBUTAN, SALAK, RAMBUTAN, /local-fruit; all other fixtures use GET, GET, GET, /. No headers/body. Same protocol (native processURI(uri,method,"1.1"), Rust HTTP/1.1), loopback endpoints 127.0.0.1:15321 -> 127.0.0.1:8080. Native connection, URI, request-headers in that order; Rust Request construction, connection, request-headers. Native public m_rulesMessages via modsecurity/rule_message.h and Rust tx.messages() are enumerated after headers. Native raw m.log() and Rust Debug retained data are saved in addition to OBS lines. No callback/audit sink was installed; original native server-log-callback warnings are saved on stderr. Configuration: SecRuleEngine On, ordinary finite synthetic fruit labels and pass/log/nolog actions only. Successful selected/literal rules set ordinary TX witnesses; later ordinary rules test those markers and log nested witnesses. No host-only TX preloading/readback, no diagnostic patch.

run.sh is the exact final build/execution command sequence; status.txt has every exit status (all builds and 30 fixture executions exit 0). Native compile: g++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity). Rust: cargo build --locked -p modsec --example t1994_pair in each source clone. Run executables immediately built from these sources; no archived binary was used. Initial runs used temporary clones in this worker. I then created a clean=true scratch container (handle b7dcd486-6122-41b4-ac1e-f6d20131b90e, preheated_from=null, assigned revision 9b8606bf3cba71ef4ada145ba88ebeef27a4481d), transferred this source-only archive, and ran reproduce.sh. Its fresh source builds and all 30 paired fixture executions succeeded. clean/ retains those complete raw outcomes, commands output, identities and environment; comparison.json was byte-identical semantically (parsed JSON equality) between initial and clean runs. This is my repeat, not another independent agent assessment. reproduce.sh reconstructs both actual endpoint clones in a clean Appendix-A image with this Git history mounted at /workspace.

## Results: distinguish decision/event order from retained metadata

comparison.json contains full structured observations and separate per-comparison ordered (tx,id,msg) decision projections and retained-data comparisons. Normalization only projects OBS semantic fields; no matching field is rewritten. Native load integer includes rules while Rust load is Result; native phase 1 and Rust Continue are recorded raw, not compared as equal integers. All runs accepted and completed their measured phases. Each transaction remains separately numbered; native time/unique-id text remains raw, excluded only from the semantic projection. Event order is preserved.

| Fixture | native/base/after retained count | Salient finding |
|---|---|---|
| original | 50/50/50 | All ordered decisions agree; base has exactly 5 selected-negative data differences (199031 tx0/1/2 and 199011/199021 tx1); after all OBS agree. |
| minimal | 12/12/12 | Base selected-negative data `|` vs native full name/value (3 differences); after all OBS agree. |
| exact regression | 6/3/6 | Native+after 9271 data TX:fruit_pear\|PEAR and later 9272 witness fires; base 9271 data `|`, later witness absent. |
| ordered | 27/21/27 | APPLE then PEAR initialization, no positive candidate: native+after negative primary and both witness levels agree; base lacks retained context and both witness levels. |
| reversed | 27/21/27 | PEAR then APPLE initialization: native negative context TX:fruit_apple\|APPLE; after TX:fruit_pear\|PEAR. Primary and both witness events occur on both, but 9 data differences (3 per tx). Actual native selection follows this initialization order, not Rust's sorted-name result. |
| one-match | 27/18/18 | apple=APPLE, pear=MANGOSTEEN: native selected-negative and witnesses fire on APPLE, Rust base+after omit all 3 events per tx. Positive selected event agrees on pear. |
| first-match | 27/18/18 | apple=MANGOSTEEN, pear=PEAR: native selected-negative and witnesses fire on PEAR, Rust base+after omit them. Positive event agrees on apple. |
| absent | 18/21/21 | /^absent_/ has zero candidates: native no selected-negative event, Rust base+after emit selected-negative with `|`; literal controls agree. |
| single | 18/12/18 | One selected APPLE member, negative primary and two witness levels: native+after agree; base context empty and witnesses absent. Literal absent pear control produces no event on any. |
| all-match | 9/9/9 | Both APPLE/PEAR keys store MANGOSTEEN. No negative event on either. Positive primary metadata native pear vs Rust apple (base+after), later/nested witnesses retain pear on all. Three differences, primary only. |

The original counterexample is fixed on the measured after SHA, and the exact new regression is corroborated. This does NOT show general candidate-order or negation compatibility. Reversed-order metadata is still incompatible after the change. Mixed and absent candidate decision gaps preexist at actual base, and positive multi-candidate retained-message gap also preexists; none should be misrepresented as newly introduced by this patch. The underlying negative rule decisions in exact regression agree before too: the missing later witness is a real downstream action effect of missing context, not a changed original primary match decision. Candidate order affects retained data and subsequent ordinary actions observably, so is not merely an internal implementation detail in this scope.

## Appendix A and reproducibility scope

environment.txt records allowlisted OS/architecture, rustc/cargo/g++, pkg-config version/paths/link flags, /usr/local modsecurity.pc and optional component configure fields. Native runtime reports ModSecurity v3.0.17 (Linux). Official archive SHA256 is f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50, verified locally; source/build directory /opt/modsecurity-3.0.17. Installed reference was not modified. Optional CURL 8.14.1, GeoIP 1.6.12, libxml2 2.9.14, LMDB 0.9.31, Lua 5.4.7, MaxMind 1.12.2, PCRE2 10.46, ssdeep version unknown, YAJL 2.1.0 reported by configure. /opt/owasp-crs-4.31.0 exists but lacks .git: attempted git revision identity failed, retained explicitly. Expected Appendix-A provenance is af4996c059bb1bdfc269f685b5c816d33027f242, not independently verified here. No CRS input is used. No environment/cache/credential dump collected. Cargo dependency resolution is locked by unchanged checkout Cargo.lock; no extra Cargo dependency introduced.

Archive contains sources, exact shared rule files, commands, version/identity records and raw outcomes only, NOT executables or build/cache trees. Extract to /tmp/t1994-pair in kon-modsec:swarm-v2 (or equivalent Appendix-A installed build environment), mount a Git source checkout with both commits at /workspace, then bash /tmp/t1994-pair/reproduce.sh. No network traffic or external target is needed. Normal Cargo build may consult its ordinary dependency registry/cache if not prepopulated; no --offline assertion made.

## §5.3 omissions and separate checks

Measured: full rule acceptance, connection/request-header stage outcomes, retained event rule IDs/messages/data and ordering, marker-dependent later/nested rule effects and fresh-transaction repetition. Original RAMBUTAN/SALAK/RAMBUTAN demonstrates fresh-state/method variation. No claim for captures, transformations, unrelated selectors/operators, malformed macro/loading error coverage, bodies, response/logging phase execution, audit/error sink equivalence, intervention/status/redirect (not queried), persistence/expiration, arbitrary variables or full compatibility. No official tests, real policies, random corpus, security tests, exploit inputs, instrumentation or offensive research. This is bounded Phase-1 synthetic evidence, not §5.1 independent verification or final acceptance. Build passed separately at each SHA. This assignment did not run Cargo test, Clippy, rustfmt or workspace suites; none are implied by the successful builds. No project-authored unsafe or FFI source was changed; native code is temporary reference consumer only.
