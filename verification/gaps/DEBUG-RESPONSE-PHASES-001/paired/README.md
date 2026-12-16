# T-1666 paired measurement (participating designer evidence, not independent acceptance)

Exact Rust before 805b512e242e260c2eeb25490431dccc6da6cac4; after e4b3a57e6a8dc5ec2e9a7a722d617e3323f328b5. Native installed public C++ API: unmodified ModSecurity v3.0.17. No product/Git/GitHub changes by this study. C++ reference only, never linked into production Rust.

Reproduce: extract evidence as `/tmp/t1666-response-study/evidence`, then `bash /tmp/t1666-response-study/evidence/reproduce.sh /workspace`. Distinct archived source/build roots `before` and `after`; fixed debug destination `/tmp/t1666-response-study/debug.log` deleted before AND after each invocation. No other diagnostic destinations. All clients read the identical physical `level4.conf`, `level0.conf`, or `error.conf` and `inputs.txt`; actual argv, exit codes and input hashes are in commands.json. Commands use only offline public in-process APIs. No network, detectors, interventions, traffic, instrumentation, raw caller data dumping, replay API edits or phase-control edits.

Inputs: four separate transactions, in order apple, pear, absent, apple. Each starts with GET /fruit, HTTP/1.1 200, text/plain response. Present cases have X-Fruit and body of the indicated fruit; absent has no X-Fruit and no attached body bytes (native does not append). Ten ordinary pass rules: matched/missed P1/P2 REQUEST_METHOD controls; P3 X-Fruit apple/pear log and apple nolog; P4 RESPONSE_BODY same. P1/P2 always called first. The nolog rules distinguish genuine evaluator diagnostics from retained messages.

## Results

| Case | Native outcomes | Before outcomes | After outcomes | Native/before/after callbacks | Native/before/after retained |
|---|---:|---:|---:|---|---|
| once, level 4 | 40 | 16 | 40 | 14/14/14 | 14/14/14 |
| once, level 0 | 0 | 0 | 0 | 14/14/14 | 14/14/14 |
| repeat P3/P4, level 4 | 64 | 16 | 40 | 20/14/14 | 20/14/14 |
| invalid debug level fruit | 0 | 0 | 0 | 0/0/0 | 0/0/0 |

For once level4, native and after have identical **ordered (transaction,phase,rule,matched)** tuples: P1 8, P2 8, P3 12, P4 12. P3/P4 each contain 5 true and 7 false outcomes. Before retains only the same 16 P1/P2 tuples. All three once configurations have equal ordered (transaction,rule) associations in retained and callback channels **separately**; 6 response-stage messages per channel. Zero level produces zero bytes on all three while ordinary messages remain. Error control rejects loading on all three (exit 3), before any transactions. Transaction 4 repeats apple after pear/absent with original associations/results, testing fresh state.

Repeat limitation: native ordinary P3/P4 calls evaluate again (24 outcomes per response phase), whereas current Rust ordinary APIs evaluate once. This pre-existing API behavior differs in message multiplicity too and is explicitly NOT fixed or claimed compatible. No re-entry API used. Raw output preserves all repeats. No claims on other response processing, failures during evaluation, chains, detectors, unusual inputs or full debug-language parity.

Native `Rule returned 0/1` is read as an evaluator outcome associated with its preceding `Executing operator` rule and current `Starting phase` and transaction prefix. It is NOT a rule message, callback, retained message, phase result or pass action. Rust `rule_evaluated` is mapped to that role; native language/actions/lifecycle lines are not claimed byte-equivalent. Transaction suffix fruit-txN maps one-to-one to Rust transaction:N in these single-process clients. No timestamps or addresses occur in the retained benign diagnostics. Raw streams are preserved; normalized.json and normalize.py retain full outcome order and all channel association lists, with meaningful equality assertions. Phase success comparison is native 1 vs Rust Ok(Continue), not numeric equality.

Build: C++ g++ -std=c++17 via pkg-config and Rust cargo build -p modsec --locked --offline (default dev profile), plus rustc --edition=2024 public clients, both successful. Distinct before/after build and client-build logs included. This measurement did not run product tests, Clippy or fmt; those remain author's separate checks. Cargo.lock unchanged. versions.txt captures compilers, runtime native version is in raw stdout, installed linkage/components and archive hash. Source-provenance script checks source archive identity; advisory-source-check.txt is published release changelog/license metadata only, not comprehensive current advisory assessment. No new dependencies. Source-only archive omits executables, object files and build trees; includes executable source/reproduction scripts and raw evidence.

§6.4: this evidence adds no project production code, FFI wrapper or unsafe object. Temporary C++ reference client only; actual product impact assessment remains with author/independent review. Do not count this participating designer study as independent review or safety verification.
