# T-2120 participating author evidence (paired BEFORE / AFTER)

This is participating Designer evidence, **not independent verification**. Public source counterexample: PR #1024 issue comment 7792546821, read in full via read_discussion (all five entries, next_offset null). Specifically reproduces the reported second phase-5 message even under audit Off; not a serializer-byte comparison.

Actual task workspace.base, primary initial endpoint, and disposable BEFORE source endpoint: `2fc5c691b0d437336dee5658642154927083d941`. No product modifications. Only a temporary Rust example added to disposable source tree. Compile both supplied source clients; no archived executable is evidence input. Reproduce: extract at `/tmp/logging2120` in the reference image, run `bash /tmp/logging2120/reproduce-before.sh` with the source base available in /workspace.

## Physical inputs and calls

Both native and Rust read the same `/tmp/logging2120/{Off,On,RelevantOnly}.conf` and `inputs.tsv` files, not independently reconstructed rule strings. Physical inode/device and content hashes recorded; files preserved for AFTER. Fixture generator documents initial creation only; do not rerun it for the paired comparison.

Rule engine On; audit mode as file name; Serial AZ at a disposable `/tmp/logging2120/disposable-audit.log`. Rules are ordinary pass/log only. GET /fruit/plum, HTTP/1.1, Host fruit.invalid, X-Fruit alternating plum/fig/plum/fig, synthetic connection 192.0.2.21:4123 -> 192.0.2.22:8080, response 200 HTTP/1.1 Content-Type text/plain, no bodies. No traffic, real destination, credentials, intervention call, instrumentation or reference modification. Native processURI order is uri, method, version, witnessed by actual message IDs 87301 and 87302.

Each mode loads once and creates fresh transactions in order fruit-a/plum, fruit-b/fig, fruit-c/plum, fruit-d/fig. Native calls phases 1–4 then processLogging three times on each same transaction. Rust phases 1–4 then either process_logging x3 (ordinary) or evaluate_logging x2 then process_logging (existing prefinal opt-in). Each retained message is read in order from public m_rulesMessages / messages(); native raw records retain phase, rule ID, message, data, match explanation, tx ID; Rust raw records retain phase, rule ID, message, data, opaque transaction association, supplied correlation ID and public TX getter. Two successive messages() snapshots are asserted equal without executing another phase.

Phase1 initializes TX.fruitcount=0. Phase5 matched plum rule increments count. Following TX rule emits expanded counter message/logdata; a later TX==2 rule emits only at second matched execution. These observable rule witnesses distinguish actual execution and intervening state from serialization or merely appending a cached message.

## Measured results

All three modes accepted both sides; native load count 6. Native phase setup and logging return integer 1; Rust returns Ok(Continue). Native integer 1 is **not** interpreted as an intervention; no intervention getter was called.

Positive native cumulative message rule IDs:
- pass1: [87301,87302,87303,87304], witness counter 1 / fruit 1;
- pass2: [87301,87302,87303,87304,87303,87304,87305], counter 2 / fruit 2 added;
- pass3: preceding list + [87303,87304], counter 3 / fruit 3 added (no second-only witness now).

Negative native: initial [87301,87302], plus one 87304 on **every** pass, each counter 0 / fruit 0; never plum or second-only messages. The fresh positive c restarts 1/2/3; fresh negatives b/d remain zero. No message/counter leakage in tested sequence.

BEFORE ordinary Rust retains only pass1 messages/counter on passes2/3: mismatch confirmed in matched **and miss** transactions, with audit Off and both active modes. Existing prefinal evaluate_logging path matches native ordered semantic phase/message/data observations at all three passes. That already-supported path does not solve a call after finalization.

Native synthetic AZ output is retained as ancillary raw evidence (12 records each under On and RelevantOnly; none under Off). Eligibility isn't contrasted using miss selection because ordinary method/URI and counter witnesses intentionally log even on a fruit miss. Native error-log stderr is retained; whole error-log parity, sink output parity and audit bytes are not claimed.

## Assertions, normalization and checks

`compare.py` validates 12 transactions and 36 native logging observations per track, distinct stable Rust opaque transaction associations, unchanged explicit correlation, exact expected ordered IDs, exact TX counter/logdata witnesses, prefinal semantic equality, and ordinary baseline mismatch/preservation. Normalized observations retain explicit tx label, execution step and ordered phase/rule/message/data fields. No timestamps or generated values are present in these compared fields. Native match explanation and Rust raw numeric transaction IDs remain in raw outputs but are not cross-engine wording/representation comparisons. This normalization is a **bounded semantic projection**, not a whole-interface parity assertion.

C++ compile: `c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity)` PASS. Initial temporary-source indentation warning corrected; initial diagnostic retained. Rust compile: `CARGO_TARGET_DIR=/workspace/target cargo build --locked -p modsec --example logging2120 --manifest-path /tmp/logging2120/before-src/Cargo.toml` PASS, dev profile. Initial client assumed Header::new; corrected to public fields, diagnostic retained. All client executions and comparison assertions PASS, while the expected ordinary compatibility mismatch is explicitly reported (not passed as parity).

No product regression suite, Clippy, formatting, coverage, Miri, performance, dependency audit/admission or independent clean rebuild of installed reference was performed or claimed by this evidence task. No dependencies changed. Installed pkg-config/runtime v3.0.17, linked /usr/local/lib/libmodsecurity.so.3; official archive SHA verified, transaction.cc and serial.cc source match archive. Exact allowlisted environment in environment.json; no full environment dump. Shared compilation cache is reused; source checkout is clean before temporary example insertion, not a clean dependency-cache build.

Limitations: fixed finite synthetic fruit inputs only, 3 calls, no concurrency, failures, reordering, other phases' repeated semantics, persistent collections, real logging destinations or full message metadata/error-log equivalence. These observations don't prove general compatibility or satisfy independent review/safety requirements.

## AFTER at exact production checkpoint

AFTER source endpoint: `ca995056bc08cea6a0d51015ed2d5db35fda1382`, checked out detached from the locally available Git object in disposable `after-src`. Both source endpoints were printed and verified against expected SHAs. No product edits or implementation commits by this Designer.

AFTER Rust uses `process_logging` for pass 1 and public `re_evaluate_logging` for passes 2/3. This is intentionally a different, explicit opt-in public call sequence, NOT a claim that legacy `process_logging` has changed. All 36 AFTER reentry observations equal the native ordered phase/rule/message/data projection. TX getter returns 1/2/3 for plum and 0/0/0 for fig; second-only rule 87305 is added only at pass 2 for plum. Stable distinct opaque transaction associations and caller-supplied correlation are retained. The 36 legacy AFTER ordinary observations equal BEFORE ordinary frozen behavior. Observation-only successive `messages()` snapshots remain equal; finalized audit serialization is not exercised by this client.

### Physical continuity correction

The disposable /tmp directory did NOT survive the resumed workspace. Thus the original BEFORE device/inodes cannot honestly be claimed preserved across turns. Exact fixture bytes were restored from artifact `9152f27d-0da4-48cf-8dab-5318f476c38b`, hashes asserted equal, and native, BEFORE Rust and AFTER Rust were rerun in this turn on ONE restored shared physical fixture set. `fixture-physical-before.json` is historical; `fixture-physical-restored.json` and `fixture-physical-after.json` identify the rerun set and show unchanged hashes/device/inodes within this paired run. These paired rerun outputs replace the earlier raw records in this combined bundle. This limitation is explicit rather than asserting unavailable continuity.

### Build/check tracking

Initial AFTER build using shared `/workspace/target` reported E0599 despite the method being present at the exact source checkpoint. The diagnostic is retained in rust-after-build.log; it is not evidence the source lacks the method. Rebuilding with a separate fresh target directory and empty RUSTC_WRAPPER succeeded. BEFORE was likewise rebuilt into a separate target with empty RUSTC_WRAPPER, and its records were rerun. This avoids relying on stale shared artifacts. These are dev-profile locked builds, not a new dependency-admission or production lint check. C++ strict compilation passed. Client execution checks, actual behavior observations and comparison assertion outcomes are recorded separately in logs/comparison.txt. A first new counter-check assertion used the wrong getter debug representation; corrected to actual `Ok(Some([ASCII-byte]))`, with no engine changes or weakened behavioral expectation.

Reproduction: extract artifact at /tmp, supply both exact source commits in /workspace, run `bash /tmp/logging2120/reproduce-paired.sh`. Clients are compiled from included source, never restored executables. All runtime destinations are disposable local temp paths. No Clippy/fmt/product tests/safety claims added. This is author evidence, not independent review. Same bounded scope and all preceding limitations still apply.


## Superseding exact production checkpoint paired evidence

The complete requested current-checkpoint package is retained under `current-paired/`, including full public #1024 comment text, shared configs and inputs, native/Rust source clients and build scripts, per-mode raw ordered outputs, normalized projections, environment/version and fixture-hash/inode manifests, checksum manifest, build and execution logs, and `current-comparison.log`. This supersedes the earlier paired observations where noted in `current-paired/REPORT.md`. The exact tested AFTER endpoint is `8e752ddfb5d704d3c1d11b349774bc2ef7656559`; the implementation production checkpoint was `ca995056bc08cea6a0d51015ed2d5db35fda1382`. The committed `current-production-delta.patch` is empty for `crates/modsec/src`, so the measured current code is production-source-equivalent to the implementation checkpoint; later task commits add only tests/evidence. `current-endpoint.txt` and `current-environment.json` record the checked endpoint and versions.

This paired author confirmation observes actual repeated evaluation, not repeated serialization: native ordered rule messages include the phase-5 counter update and a second-execution-only rule witness; AFTER calls `re_evaluate_logging` and matches the bounded native message/data sequence under Off, On and RelevantOnly. Misses and fresh transactions are present. The existing ordinary Rust `process_logging` path remains identical to BEFORE and idempotent. Read the current-paired report for exact commands, results and limits. Not independent verification; no broader phase behavior or safety conclusion is claimed.
