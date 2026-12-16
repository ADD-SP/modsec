# T-1645 participating designer's actual paired measurements

This is author-support evidence, NOT independent verification, review, or an acceptance result. Agent-3933 measured only synthetic local pass/log rules. No product edits, GitHub writes, instrumentation, intervention tests, traffic, or external interaction occurred. Native library was the preinstalled, unchanged public v3.0.17; the C++ client was freshly compiled in scratch. Rust library sources were unchanged Git archives; only the public API measurement example was added in each disposable archive. This artifact contains sources and observations, no executable binaries or build products.

## Fixed sources and builds

- BEFORE: `b77a77e84b5f3adcb8bb92b04588c004d7c7e82e`, the actual first parent of the requested #854 fix commit.
- AFTER: `8369e7f3bb70c281f19bee266106cec985d7f045`, exactly the requested fix commit. No claim is made about subsequent author revisions.
- Public origin supplied by assignment: Engine #845 comment #7761643626, original report on `81cbf7b0451a09456845f4fcbbb37234bbe7f1c0`. That older SHA was NOT separately built here.
- Native `pkg-config --modversion modsecurity` and runtime `whoAmI`: 3.0.17. Installed `/usr/local/lib/libmodsecurity.so.3.0.17`; hash in environment.txt. Official archive SHA256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Comparing all 494 archive `src/`/`headers/` regular files to `/opt/modsecurity-3.0.17` found zero differing or missing files (reference-source-check.json). The installed native library was not rebuilt during this measurement; recorded configure invocation was `./configure --prefix=/usr/local --disable-static`.
- Native client: `c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o native`.
- Each Rust archive: `CARGO_TARGET_DIR=/tmp/t1645-target-{before,after} RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t1645_measure`. Distinct fresh build output directories; both complete build logs preserved. No shared Cargo target reuse. Sources and Cargo.lock versions identical to the named archives except the added client example; original locks copied into artifact.
- Independent commands/build outcomes: native build exit 0; BEFORE build exit 0; AFTER build exit 0. No cargo test suite, Clippy, fmt, coverage, or advisory-tool run was performed or claimed; this assignment is measurement only. `normalize.py` assertions exit 0 (checked.txt).
- Environment: Debian 13.8 x86_64, rustc/cargo 1.100.1, C++ Debian 14.2.0; full versions, loaded optional component libraries, native config macros, applicable environment and commands in environment.txt/build.sh/reproduce.sh. Optional components are recorded as installed, not disabled for this experiment.

## Reproduce, exact input and observation scope

Extract this archive to `/tmp/t1645-measure` in a fresh equivalent environment with repository objects available at `$REPO` (default `/workspace`); run `bash /tmp/t1645-measure/reproduce.sh`. It archives the exact two revisions, copies `client.rs` to `crates/modsec/examples/t1645_measure.rs` only inside scratch, compiles all three clients, runs `run.py`, then checks/normalizes observations. `build.sh` and raw build logs preserve the original build commands. `run.py` preserves the exact execution argv.

The exact input is `/tmp/t1645-measure/fixtures/00-exact.conf`:

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq PATCH" "id:975930,phase:1,pass,log,msg:'longan',logdata:'self=%{RULE:msg}'"
```

Run a single pair with `./native /tmp/t1645-measure/fixtures/00-exact.conf` and `/tmp/t1645-target-after/debug/examples/t1645_measure /tmp/t1645-measure/fixtures/00-exact.conf`; BEFORE path changes only target name. All clients read the SAME physical absolute fixture paths, not reconstructed strings. The first READ record includes exact source length/hex; normalize.py asserts all three agree for all 19 files; fixtures-manifest.json records paths/lengths/SHA256.

Each file loads once and reuses its ruleset for three distinct transactions in order PATCH, GET, fresh PATCH. URI `/fruit`, version 1.1, no request headers/body; native setup uses processConnection then **processURI(uri, method, version)** then processRequestHeaders. Native connection arguments are API input values only: no sockets are opened. Observed phase is request headers (phase 1) only. The client does not invoke processLogging, response phases, interventions or audit-log sinks. Native public retained messages are read from `tx.m_rulesMessages`, with `m_rule.m_ruleId`, `m_message`, `m_data`; TX is read via the public TX collection's resolveFirst. Rust uses Engine.load, transaction, process_request_headers, messages and tx_get. Normal rules with a later plum-tail event establish continued phase execution for the variants (the exact original has no added tail).

`raw/*.stdout`, `*.stderr`, `*.exit` retain unnormalized observations, native standard warning logs and API results. Native return `headers=1` means successful API processing, NOT a shared numeric Rust enum or an explicit intervention query. Rust reports its real `Ok(Continue)` or typed error. Event ordering/IDs/message/data and missing-vs-present-empty TX are retained in normalized.json and summary.tsv. UTF-8 hex is decoded for presentation; empty native strings and Rust absent event fields are both displayed empty (raw Rust fields are read with unwrap_or("") in the **client only**, not product). Standard native warnings contain varying timestamps/unique IDs, kept raw but not used as message content. Fixed transaction indices 0/1/2 preserve association; no independent transactions are collapsed. GET observes no retained messages and no TX values in every loaded fixture, all sides; both PATCH transactions have exactly equal raw phase results, events and TX values on each side.

Completed: 19 fixture inputs, 57 executions; one native load rejection yields no transactions, so 56 successful loads and 168 phase-1 transaction attempts. All processes exit 0, including clients that intentionally print load/runtime errors instead of failing the process; semantic assertions, not process status, classify results.

## Actual results (first PATCH; repeated fresh PATCH identical)

| Fixture | Native retained result | BEFORE | Requested AFTER |
|---|---|---|---|
| 00 exact 975930 | longan / **self=**, successful phase | InvalidMacro RULE:msg, no event | Continue, longan / **self=longan**, still different |
| 01 fresh literal | lychee / self=, then plum-tail | same typed error | lychee / self=lychee, then tail: different |
| 02 absent msg | empty / self=, then tail | typed error | agrees |
| 03 present TX msg template | fruit-pear / self=;fruit=pear | typed error | self=fruit-pear;fruit=pear: different |
| 04 missing TX msg template | fruit- / self= | typed error | self=fruit-: different |
| 05 empty expanded msg template | empty / self= | typed error | agrees |
| 06 literal logdata | rambutan / self=rambutan | agrees | agrees |
| 07 assignment literal | quince / self=;copy=quince, witness copy=quince, TX.copied=quince | logdata error before copy becomes observable | self=quince;copy=quince: different; TX agrees |
| 08 assignment template | fruit-pear / self=;copy=fruit-pear, witness and TX=fruit-pear | logdata error; fruit seed survives, copied absent | self=fruit-pear;copy=fruit-pear: different; TX agrees |
| 09 assignment no msg | empty / self=;copy=, TX.copied present-empty | typed error; copied absent | agrees |
| 10 nolog assignment | witness / copy=guava, TX.copied=guava | agrees | agrees |
| 11 prior logged msg | previous-apple; current-pear / self=; tail | prior event retained, then typed error | current-pear / self=current-pear: different |
| 12 unknown REQUEST_BASENMAE | load rejection; no transaction | load accepts, matching runtime typed InvalidMacro, no event | same as BEFORE |
| 13 RULE:unknown | apricot / self=; tail | typed InvalidMacro | same typed InvalidMacro |
| 14 known RULE:rev | apricot / self= despite declared rev 7 | agrees | agrees |
| 15 known REQUEST_METHOD | apricot / self=PATCH | agrees | agrees |
| 16–18 assignment-only literal/template/absent | TX.copied=quince / fruit-pear / present-empty, witness and tail | all agree | all agree |

Important: retained-logdata metadata is NOT assignment readback. For an ordinary rule, assignment `%{RULE:msg}` reads the current declared message, whereas retained logdata `%{RULE:msg}` is empty in these measured native cases even when the event retains a nonempty label and TX-backed template. A previous retained event does not supply it. Nolog and assignment-only controls verify assignment behavior without reaching the failing logdata path. BEFORE copied-absent in 07–09 is not evidence assignment expansion itself is broken; its retained logdata failed first. Known RULE:rev being empty and REQUEST_METHOD remaining nonempty distinguish contextual RULE behavior from a global macro fallback.

Read-only source corroboration (not a replacement for measurements): native log_data.cc calls `data(transaction)`, which evaluates the runtime string without a rule argument; RunTimeString::evaluate(t) delegates evaluate(t,NULL). Current RULE:msg reads require rule metadata. Exact excerpts/line numbers in native-source-references.txt. No native source/library was edited or instrumented.

## §5.5 deduplicated update for the author

Use existing **RULE-MSG-RETAINED-LOGDATA-001**, not a second Gap for the same retained-logdata counterexample. The requested 8369e7f record and regression expectation `self=longan` are contradicted by the actual paired observations and must be corrected. Status at **this measured revision**: **OPEN / fix incomplete**, participant measurement, independent verification still required. Original pre-fix error is confirmed; the attempted fix replaces the error with incorrect nonempty metadata expansion. Preserve all 19 fixtures/raw results as linked controls. Do not close from these participant results or infer current author-head behavior.

Unknown controls 12–13 are not silently counted compatible: they exhibit existing reject-stage / unknown-member behavior differences on BOTH measured Rust revisions. They are not a reason to apply a global empty fallback, weaken typed errors, or claim this task fixes all unknown macros. Search/triage those separately if needed; do not deduplicate them into this Gap merely because Rust says InvalidMacro. Ledger search found existing RULE-MSG-RETAINED-LOGDATA-001, RULE-MSG-READBACK-001 and T1460-rule-metadata-rhs; assignment controls belong as protected related scope, not evidence they share this context-sensitive root. #845 assignment support, #821 plural matched-values, T1637 event selection are not modified or claimed fully verified here.

## Sources/licenses/advisories and limits

No dependencies added/upgraded, no production FFI integration. Cargo.lock retained for both revisions. Offline cargo metadata --locked --offline succeeded; dependency-sources-licenses.tsv preserves resolved manifest source/license declarations (not a legal audit). Native archive/source licensing: Apache-2.0. The public upstream local CHANGES was checked for recorded published advisory IDs, saved as IDs/version references in local-published-advisory-notes.txt; no current advisory database/distro changelog cache was available. External advisory freshness was not checked because this assignment prohibits network/live interactions. Thus no comprehensive advisory-clean or Rust dependency age/admission claim. cargo audit/deny optional and not run. No security testing or advisory reproduction.

Only ordinary, phase-1, nonchain pass/log metadata cases are measured. No full engine regression suite, logging sink equivalence, phase2/response, update-action permutations, chain inheritance, persistent collections, plural matches, primary-event selection, or later commit was tested. This is a compact source evidence handoff, not a product fix or permanent repository regression insertion; the active author owns those edits.
