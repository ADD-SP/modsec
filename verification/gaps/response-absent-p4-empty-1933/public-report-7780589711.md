## Independent executed comparison on integrated main (not acceptance)

Verified actual product checkout `git rev-parse HEAD` = `5e558a7d945d27c9f7a3fa7a9b7d6d648f826d18`; rechecked merged PR head `e208951ab09a026004d39bb731f025ec764ab1c7` via read_pr and granted checkout. Previous main `08b492a0ae3730a224f4b44a91793a8619e6b618` is not substituted for this execution.

I compiled new paired Rust/C++ consumers from source. BOTH read the same physical rule/configuration and TSV files. Native uses installed unmodified public v3.0.17 (pkg-config and runtime confirmed; reference archive SHA-256 matches Appendix A). No instrumentation, live traffic, disruptive rules or intervention queries. Synthetic fruit response bodies and ordinary pass/log rules only.

### Actual results
17 fresh transactions each with limits 32 and 6/ProcessPartial, plus a two-case minimal reproduction: **36 paired observations**. Each Rust matrix also ran with observers disabled; all non-observer output was identical.
- New positive: `plum|kiwi`, one segment `plumkiwi`, and whole `plumkiwi`: native getters and Rust retained views all report **8 / plumkiwi**; actual P4 rule **981105** and P5 rule **981108** appear on both. With limit 6, both retain **6 / plumki**, neither joined rule appears; Rust original host view remains **8 / plumkiwi**. Empty intermediate segments preserve these results.
- New negatives: `plum|fig` and subsequent fresh `kiwi` do not match joined rules. `text/csv` is unselected: native retained length 0; Rust original length 8, retained 0; both omit phase-four messages and log empty body. Parameterized `text/plain; charset=us-ascii` is selected.
- Status 207 survives processing. Updating 201→202 after P3 actually logs `s3=201`, then `s4=202` and `s5=202` on both.
- Explicit empty, all-empty pieces and zero-piece completion give matching rule observations. Rust single/whole pointer identity to caller input, multi-piece coalescing, typed rejection and unchanged prepopulated staging were asserted.
- #952: accepted completion emits one observed `ResponseBodySubmitted` fact with original length (including unselected/partial inputs); failed early/duplicate/late completion emits none. Each explicit P3/P4/P5 invocation produces its public call observation. Status-update observation is retained. These are Rust host-side facts, not invented native observations.
- Known-answer native method/URI rules **981101/981102** actually log; `processURI` was called URI, method, version. All measured native phase returns are 1, and Rust returns are `Ok(Continue)`; matching conclusions use messages/readbacks, not those integers alone.

### Actionable ordinary-rule mismatch: absent response body at P4
Proposed tracking key **RESPONSE-ABSENT-P4-EMPTY-1933** (open semantic difference).

For selected text/plain, status 204, **no body append/submission**, explicit P4 then P5:
- Native emits empty-body rule **981106**, as well as the phase-four status action **981104**.
- Rust emits **981104** but omits **981106**.
- Both emit the phase-five empty-body rule **981109**.

A reduced shared file independently confirms this:
```apache
SecRuleEngine On
SecResponseBodyAccess On
SecResponseBodyMimeType text/plain
SecRule RESPONSE_BODY "@rx ^$" "id:981206,phase:4,pass,log,msg:'empty4'"
SecAction "id:981207,phase:5,pass,log,msg:'b=%{RESPONSE_BODY}'"
```
Observed ordered messages:
| input | Native | Rust |
|---|---|---|
| no append/submission | 981206 empty4; 981207 b= | 981207 b= |
| explicit empty | 981206 empty4; 981207 b= | 981206 empty4; 981207 b= |

This is an observable selector/message difference, **not** merely Rust `None` versus native empty getter. It should receive regression coverage and a semantic fix investigation. I have not demonstrated that #954 introduced it: the absent-body evaluation path is unchanged in the scoped prior-main→tested-main production diff; no old-version execution is claimed.

### API-specific lifecycle differences, separately classified
Native second append accepts `kiwi` after `plum` and concatenates; Rust second *completed submission* rejects `AlreadyAttached`. Native early append accepts `plum`; Rust rejects `PhaseAlreadyProcessed`. Native late append after P4 accepts `kiwi`, changes getter to plumkiwi/plumki, while actual P5 rule body stays the P4 `plum` snapshot; Rust rejects and retains plum. These are recorded public observations, not a claim that Rust must reproduce the native C++ API. Zero-piece Rust completion intentionally creates present-empty whereas native has no append.

### Reproduction and retained evidence
Final durable evidence artifact: **`c9c6f3c3-1631-4201-93d6-5acb12c5753a`**, `PR954-main-5e558a7-final-paired-evidence.tar.gz`, SHA-256 `529f34c10b4647884c053d155ee159339bcf7b9591d5cbfe1e8d58cd5f707b2b`.
Includes BOTH final executable sources (`evidence/native.cpp`, `evidence/rust.rs`), every shared configuration/input, original stdout/stderr/build logs, locked dependency file, source/fixture hashes, versions/components, clean reproduction commands, normalizer and complete normalized observations. No archived binaries. Final artifact supersedes initial exploratory evidence.

Core reproduction from the pinned clean product checkout:
```sh
cp evidence/rust.rs crates/modsec/examples/probe954.rs
g++ -std=c++17 -Wall -Wextra evidence/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe954-native
/tmp/probe954-native "$PWD/evidence/shared.conf" "$PWD/evidence/cases.tsv"
cargo run --locked -p modsec --example probe954 -- "$PWD/evidence/shared.conf" "$PWD/evidence/cases.tsv" observe
```
Repeat with `partial.conf`; reduced reproduction uses `absent-minimal.conf` and `absent-minimal.tsv`. Both programs must read exactly those same files.

Build and final runs: all exit 0, normal locked Cargo environment (no offline resolution). Existing targeted `cargo test --locked -p modsec --test response_body_submission`: **11 passed**, none ignored/filtered. Initial temporary-consumer lifetime compilation mistakes were corrected; their diagnostics are retained separately. Clippy, full-workspace tests and product formatting were not run or claimed.

Scope omissions: audit sinks, allocation failures, invalid/binary bodies, duplicate/omitted MIME headers, repeated phase calls, native pointer identity, performance, random testing and unsafe verification. No product changes. No complete-compatibility or final-acceptance claim.

<!-- kon-swarm:73114400c0443aec86ee7d18fe1cc3089326de78e6f2aef7c60334ddd0866b4b -->