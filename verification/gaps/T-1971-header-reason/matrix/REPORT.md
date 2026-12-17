# T-1971 additional paired public-client measurement
Participating design evidence, not an independent review or Safety report. Agent-4712, 2026-12-16.
Product endpoint asserted before execution and again after: a7adcc604c373a35623e1d48f9540795d898af59.
No product edits, commits, PR writes, votes or private ABI/safety testing. Fresh scratch container at that endpoint.
Read full task T-1971 and public reviewer findings #6378171177/#6378174488; read full original public counterexample #7781764370 (PR #871). The latter is historical context only; conclusions below come from NEW executions.

## Reproduction and settings
Restore this source/evidence bundle at /tmp/matrix1971 and product checkout at /workspace at the endpoint above. Run:
    bash /tmp/matrix1971/reproduce.sh
Final reproduction exit 0. Both clients are compiled from included source, extending the existing T-1971 source clients. No archived executable is used.
Rust uses a normal separate Cargo consumer of the public modsec crate, default dev profile, RUSTFLAGS='-D warnings', --locked --offline. All 38 registry entries (version/source/checksum) match product Cargo.lock; both locks retained. No dependency update.
Native uses c++ -std=c++17 and pkg-config flags, installed /usr/local library. Runtime whoAmI and pkg-config both say 3.0.17.
versions.txt, native-settings.txt, native-dependencies.txt and provenance.out retain bounded allowlisted versions/settings. Native build flags C/CXXFLAGS=-O1 -g0. Official archive SHA-256 matches Appendix A. All 481 archived src/header C/C++ files selected by provenance.py were byte-identical to /opt/modsecurity-3.0.17; installed and source-build library SHA-256 both e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0. No source modification, hooks, callbacks or instrumentation.

Every paired invocation reads the SAME physical .conf and .tsv files, not independent equivalent strings. No network. Connection metadata is inert loopback strings/ports only; URI /label, method GET, protocol HTTP/1.1, response 200/HTTP/1.1, no body attachments. SecRuleEngine On, SecAuditEngine Off; ordinary pass/log or pass/nolog synthetic fruit labels only. No interventions, sinks, policies, security/vulnerability tests, attack data, traffic, official tests or scenario execution.

## Executed matrix and observations
shared.conf has three ordinary REQUEST_HEADERS:X-Label @streq kiwi rules: phase 1/ID197101, phase 2/ID197102, phase 5/ID197103. Their msg strings are deliberately identical, so only text-based association would be insufficient.
input.tsv transaction order and final cumulative retained message counts, identical on both:
- positive X-Label=kiwi: 3
- negative X-Label=plum: 0
- case x-LaBeL=kiwi: 3
- empty X-Label=(empty): 0
- repeated_unique X-Label=plum then X-Label=kiwi: 3
- empty_then_match X-Label=(empty) then X-Label=kiwi: 3
- ambiguous two X-Label=kiwi fields: 3
- absent zero headers: 0
- repeat5 X-Label=kiwi: 3 after first phase-five evaluation, 4 after second
- fresh_miss X-Label=plum: 0
- fresh_positive X-Label=kiwi: 3
Each begins at zero. Ordinary phases 1–4 execute once; phase 1 retains ID197101, phase 2 appends ID197102, phase 5 appends ID197103. Repeated phase five appends another ID197103; no collapse by equal ID/text. Fresh loaded-rules reuse isolates transactions.

Native snapshot records contain public m_match/m_reference, own-transaction association, phase, rule ID, origin path/line and msg. Rust snapshots contain public messages(), message_contexts(), message_match_reason() and an out-of-range reason control. All associations are correct, paths/lines agree, occurrence order is retained. Rust process-local transaction tokens remain distinct for the 11 transactions. No native pointer addresses or private environment collected.
Native ordinary phase returns were 1; Rust returns were Ok(Continue).
The repeated-phase mapping is EXPLICIT: native processLogging twice versus Rust evaluate_logging once then process_logging once. This equalizes evaluations only; it does not assert full native/Rust finalization equivalence.

Specific successful-reason observations:
- Unique untransformed matches yield Rust Some(RequestHeaderEquals) with exact successful selected-name bytes, matched kiwi and expected kiwi. The repeated_unique case does NOT return the first nonmatching plum.
- The name-case case preserves REQUEST_HEADERS:x-LaBeL on both.
- Native reference positive/case v29,4; repeated_unique v43,4; empty_then_match v39,4.
- Ambiguous duplicate kiwi: native one message per rule with reference v43,4v29,4 and kiwi explanation; Rust one message per rule but reason None. This is an intentionally unavailable richer native explanation, NOT complete explanation parity.
- All numeric native references remain raw; no Rust offsets or equivalent numeric span are claimed.

Additional fixtures actually executed against the full SAME input.tsv sequence:
- quiet.conf ordinary nolog: both accept; 67 snapshots have zero messages; no per-message reason exists. Absence alone does NOT prove the quiet native rule failed to match.
- transformed.conf ordinary lowercase + @streq: both accept, seven distinct logged occurrences; Rust reason None throughout while native retains transformation references.
- upper.tsv X-Label=KIWI paired against transformed.conf: one retained record; native m_match Value KIWI, operand kiwi, ref v29,4t:lowercase; Rust reason None. Against untransformed shared.conf both have zero records. This is a discriminatory transformation control, not a declaration-only transformed case.
- negated.conf !@streq kiwi: both accept, five distinct records (plum/empty nonmatching candidates); native explains plum or empty (empty ref v29,0), Rust reason None.
- contains.conf @contains kiwi: both accept, seven distinct records; native Contains refs include o0,4; Rust reason None. This is a supported rule/operator outside this bounded reason API, not a loader failure.
- empty-operand.conf @streq with empty operand: both attempted and rejected during loading; native syntax error, Rust typed Syntax/@streq requires a non-empty parameter. No transaction constructed, no reason index exists.
- invalid-phase.conf phase:6: both attempted and rejected, native Unknown phase:6, Rust typed Syntax/invalid phase. No transaction constructed.
The attempted load errors supply ordinary error paths without forced backend failures or unsafe/fault injection. Accepted valid untransformed streq cases do not produce runtime errors in these measured phases. No fabricated runtime-error evidence or unsupported chain coverage.

## Raw and normalized evidence
*.native.out / *.native.err and *.rust.out / *.rust.err contain unfiltered ordered raw public-client readbacks and native passive default diagnostics. Runtime Rust stderr is zero bytes in ALL nine invocations, including load-rejection clients that intentionally print errors to their own stdout. Build stderr is separate.
normalized.json preserves ordered snapshots, calls, occurrence keys, owner tokens, origins, native match/reference strings and Rust reasons separately, plus decoded ASCII byte arrays for supported reasons. It never collapses repeated records, reorders observations, or turns reason None into equality. No nondeterministic field is replaced in raw files. Common equality checks compare label/snapshot/occurrence, phase, ID, line, msg, plus explicit same physical path checks; reason availability/native refs are intentionally outside that common projection and retained separately. No broad diagnostic/whole-engine parity is inferred.
normalization.out:
- shared 67 snapshots / 74 cumulative record observations / 22 distinct occurrences
- quiet 67 / 0 / 0
- transformed 67 / 36 / 7
- negated 67 / 25 / 5
- contains 67 / 36 / 7
- upper transformed 6 / 5 / 1
- upper untransformed 6 / 0 / 0
All common ordered records and snapshot counts agree. Two paired load rejections retained.
Counts of cumulative observations are NOT counts of new messages. Only the occurrence index within each distinct transaction identifies a retained occurrence.

## Separate check ledger
Exact endpoint above, scratch product unchanged:
- Native client build: c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native — passed.
- Rust public consumer / affected modsec build: RUSTFLAGS='-D warnings' cargo build --locked --offline --manifest-path client/Cargo.toml — passed, default dev profile; full workspace build not run.
- Actual paired executions: reproduce.sh commands — passed; parser captures both expected load rejections instead of treating them as absent evidence.
- Measurement assertions: python3 normalize.py — passed.
- Source/lock provenance: python3 provenance.py — passed.
- Rust test suites/official tests: not run in this measurement assignment.
- Clippy: not run. Formatting: not run. Safety/ABI tests: not run. No implication from build or assertions to these separate steps.
Initial consumer build used --offline to generate its lock; final reproduction used --locked --offline. An exploratory shell summary exited 1 at its final grep because an intentionally rejected empty-operand fixture had no transaction record; all underlying paired executions had completed, and final reproduction exited 0. No failing product test was suppressed.

Scope: finite benign public-client observations only. No concurrent ordering, transformation/negation/contains reason support, chain explanation, general span matching, all logs/metadata, forced runtime failures, native finalization parity, private ABI or §6.4 conclusion. Permanent integration regression coverage and PR changes belong to assigned engineer, not this evidence-only designer.

Standing check guidance handed to implementer: group related Rust integration tests as modules in few shared binaries; run affected tests first; broad workspace scope for integrated/uncertain changes or mission requirements. Track command/revision/configuration/scope/outcome separately for build/tests/Clippy/fmt; preserve successful unaffected checks after a later failure and rerun affected/unconfirmed steps only. cargo audit/deny optional, >336h lock admissions still apply to new versions. Pure Rust preference is not a mature FFI ban; production libmodsecurity prohibited; actual affected unsafe needs required independent current-head per-object evidence. No such code/dependency change is made here.
