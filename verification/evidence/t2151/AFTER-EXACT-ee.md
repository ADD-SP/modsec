# Exact production checkpoint AFTER

Participating-author Designer evidence, NOT independent verification or Safety evidence.

Concrete author request: verify integrated production checkpoint ee02042722d6ff923c71e41f325ae42baa7effa8. get_task T-2151 confirms actual fork d0797e29701d72374e6b1fddef128191574164eb. No moving-main or PR-base origin substitution.

Primary and disposable source endpoints both printed exact ee02042722d6ff923c71e41f325ae42baa7effa8; disposable status was empty. Product was not edited. Frozen evidence was restored from the tracked verification/evidence/t2151 directory at that checkpoint to /tmp/t2151-final/evidence. Original /tmp files did not survive turn reset; no original-inode continuity claim. Input checksum verification passed before and after execution. Reference and BEFORE observations are the original measured records, reused without rerunning for packaging. Both clients originally consumed identical physical rule/transaction paths; exact AFTER consumes their checksum-verified restored bytes.

## Reproduction

Supply clean source checkout at the exact SHA above and this evidence directory; then:

```
sha256sum -c inputs.sha256
python3 reproduce.py --source /tmp/t2151-final/source --label afteree
python3 normalize.py
python3 compare_exact.py
```

Source checkout was made with git clone --shared --no-checkout /workspace /tmp/t2151-final/source, then git checkout --detach at the exact SHA. Optional --reference recompiles the saved C++ public client against pkg-config modsecurity and consumes the same files, not archived executables. No reference engine modifications or instrumentation. Original provenance is REPORT.md; intermediate findings are AFTER.md and AFTER-UPDATED.md.

## Separate outcomes

* External public Rust client cargo build --offline --locked: PASS, debug profile, 19.87s. Exact command and SHA in records/endpoint-afteree.txt; build log rust-build-afteree.txt.
* All 28 finite client executions completed with zero process exit codes. Rejection records also exit zero; this is NOT 28 compatibility passes.
* Normalization: PASS, 140 historical/current observations, 15 BEFORE evidence assertions.
* Exact AFTER control assertions: 10 PASS, records/assertions-exact.json. These are evidence assertions, not product test results.
* Full-file observable equality: 10/28 at exact AFTER, versus 3/28 BEFORE. All 8 bounded core controls (excluding core-unbound) equal reference across ordered three transactions. 28/28 exact AFTER normalized observations unchanged from recorded f0 checkpoint.
* Missing/empty argument rejection and equals-form acceptance match reference. Equals runtime remains unequal due to separately scoped bare RESOURCE macro behavior; acceptance is not full execution compatibility.
* Remaining unequal files retain out-of-scope bare RESOURCE/RESOURCE.KEY and unbound-write limitations. See records/comparison-exact.tsv and raw records; no omissions or inferred matches.
* Product test suite, Clippy, formatting and production build were not run in this measurement; author owns those separate checks.

Normalization retains ordered rule messages/logdata, transaction indices, load decisions and runtime errors; only successful stage return representations are unified and rejection diagnostic wording excluded from equality. Raw diagnostics remain intact. No timestamps or identities emitted. Versions are narrowly allowlisted in environment-afteree-allowlist.txt. Only benign fixed local fruit pass/log inputs: no traffic, intervention calls, corpus, scenario runner, instrumentation or security work. No product edits or commits. Scope does not prove general compatibility, audit sinks or body/response phases. Source-only archive excludes source checkout, targets, executable clients and caches.
