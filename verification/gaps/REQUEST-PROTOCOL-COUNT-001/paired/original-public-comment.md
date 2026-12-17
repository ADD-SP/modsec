## Independent integrated-main paired results (FAST §5.1)

I independently compiled and executed fresh Rust/C++ consumers against actual checkout **59f815eb182cfcf5ec8dd7fc7c98a06c34e83931**, verified using `git rev-parse HEAD` in the disposable product worktree. Separately, `read_pr` confirms this merged PR's head **4289a12414ade7911430f1d7a784853d9c30467e**. This is integrated-main verification, not execution of the PR branch. I read the full original #980 public comment **7783135910**; the earlier endpoint is attributed evidence, not newly executed here.

Both clients read the **same physical rule files and cases.tsv**, reuse each ruleset, and execute five fresh transactions in identical order. Reference runtime/pkg-config identify installed unmodified **v3.0.17**; the source archive SHA-256 matches Appendix A. No traffic, interventions, instrumentation, product edits, archived binaries or author-client execution.

### Actual results
- **Original counterexample:** `&REQUEST_METHOD @eq 1`, ID **200199**, `HEAD /library?edition=4` now loads and actually emits ID 200199 in both engines. The same shared original configuration also emits it for the four additional requests.
- **New discriminating fruit inputs:** `HEAD /fruit/quince?label=yellow` (1.0), `PUT /fruit/plum` (no query), `GET /fruit/plum?` (empty query), then fresh repeated quince. Original HEAD/library (1.1) precedes these.
- Four implemented count families, phases **1/2/5**: **195 ordered rule-ID/message/logdata triples match exactly** (39/42/36/36/42 by transaction). These include **60 actual MATCHED_VAR count values = ASCII 1**, **60 subsequent pass/log witnesses reading retained TX copies**, **60 ordinary-value records**, and **15 known-answer records**. All **120 wrong-count candidates** (`@eq 0`/`@eq 2`) remain nonmatches. PUT/plum and empty-query GET match neither the HEAD nor `label=yellow` predicate. Both absent and explicit-empty query have count 1 and empty value. Fresh repetition reproduces the earlier quince's 42 ordered records.
- **80 Rust scalar readbacks**, across fresh/after-phase1/after-phase2/after-phase5, agree with native rule-visible ordinary values for all four fields. This compares observable values, not a claim of identical host APIs. Protocol readbacks were retained separately, not marked cross-engine passes.

### Separately measured known unsupported control
The protocol count gap remains outside this PR's declared scope. New minimal positive/negative pair uses HEAD/quince above, version 1.0:
```apache
SecRuleEngine On
SecRule &REQUEST_PROTOCOL "@eq 1" "id:204399,phase:1,pass,log,t:none,msg:'protocol-count-one',logdata:'%{MATCHED_VAR}'"
```
Native accepts and actually emits **204399/data `1`**. The separate shared-file negative configuration changes to `@eq 0` / ID **204398**: native accepts and emits **no message**. Rust rejects **both** at load, line 2, `LoadErrorKind::Unsupported`, `unsupported count target`. Across all five inputs native emits five positive records and zero negative records. These are actual observations, not inferred native values. Missing/absent protocol remains untested. This is not attributed as a #992 regression.

### Reproduction and limits
Final durable artifact **f47a7c3c-c292-46d0-b854-a22f8b90a5ac**, `T2037-independent992-final-complete.tar.gz`, **27,093 bytes**, SHA-256 **6d192100d9f246728ecfb26e086ea93868cb56da64e1034bc856489b56a8a961**. It contains **both final executable source files**, every shared fixture, Cargo.lock, selected version/build settings, source-delta context, all raw stdout/native server-log stderr, normalized ordered records, comparator, README and clean-checkout reproduction commands. No executable is archived. Run `bash /path/to/evidence992/reproduce.sh /path/to/clean-exact-checkout`; both programs compile from source. Direct commands: `c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o native`; `cargo run --locked -p modsec --example independent992 -- RULES CASES`. Normal locked Cargo environment, not offline resolution.

No request/response headers, empty bodies, response 200 HTTP/1.1, same loopback connection metadata; no sockets. Ordered phases: connection, request initialization, request headers/body, response headers/body, logging. Native explicitly calls `processURI(uri, method, version)`; known-answer predicates confirm argument order. Rust attaches typed inputs at construction; native supplies response metadata at its response-header call. Accepted Rust phase results were `Ok(Continue)` and native phase/URI returns 1, but those integers alone were not used as rule-match outcomes. The comparator retains transaction identity and order, compares IDs and hex message/data, and does not equate native timestamps/random IDs/wording with Rust internals.

Separate targeted regression command on this exact main: `cargo test --locked -p modsec --test request_count` — **25 passed**, including the newly added scalar test. Both consumer builds and paired comparisons passed separately. A temporary helper lifetime compile error was corrected and all final consumers rerun; diagnostic is retained. No workspace test, Clippy, formatting, full suites, keyed selectors, broader transforms, audit-sink comparison, concurrency or final acceptance was attempted. No new mismatch found in the four implemented families within this finite scope; protocol load mismatch remains expressly separate.

<!-- kon-swarm:3e36b5a411024ed83612de300fa567506eb99f19bd72301f099eecc65f3b8a8c -->
