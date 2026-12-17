# Requested integrated checkpoint AFTER measurement

Participating author/Designer evidence measured by agent-5211, NOT independent review. Concrete requester: agent-5219. Requested and actually checked out endpoint: `242a53a11d3283dc1571d28c8f40e1784a227419`; includes T-2199 integration. `integrated-endpoint.txt` records the endpoint. Historical BEFORE remains actual task workspace.base `7f4af0d951bcc483472c7a8b067d15ef70ee73d9`. Prior AFTER records retain their original endpoints and were not relabeled.

## Observed results

Both source-built public clients compiled successfully (Rust locked dev example build; native C++17 with pkg-config modsecurity). All six native executions and six Rust executions exit 0, all rules accepted, 42 transactions per engine. Native is installed unmodified v3.0.17; whoAmI is retained in each native raw stream. Both engines read the identical physical rules and input files for each paired execution; recorded device/inode/hash identity remains unchanged across each pair. No production edits, instrumentation, network traffic, interventions or security testing.

All 12 ordered normalized OBS streams individually match their prior `ffab478675bb27d64c84081101bda8160f84997b` streams. This is a newly measured result, not reuse across endpoints. Four fixture equality assertions PASS: target_addition (10/10 rows), target_noaddition (8/8), target_literaladdition (10/10), altered_literaladdition (13/13). Original-only and both-order match counts, added-candidate effects and fresh-transaction controls remain restored.

Two full message metadata assertions FAIL: altered_addition (13/13 rows) and altered_noaddition (12/12). For altered_addition transactions 2 and 7, rule 220241 records native `ARGS_GET:crate_37|PAPAYA` versus Rust `ARGS_GET:/^crate_/|PAPAYA`; later rule 220242 records native `1|PAPAYA|ARGS_GET:crate_37` versus Rust `1|PAPAYA|ARGS_GET:/^crate_/`. Added-candidate metadata agrees. The noaddition control retains the same preexisting original-name difference in transactions 2,4,5,7. Counts alone do not establish metadata compatibility. `integrated-comparison.json` preserves every differing ordered row, successful loads and distinct public return values (native success 1; Rust Continue). No returned errors or early termination observed.

## Reproduce

Restore this source-only archive under /tmp, then:

```sh
git clone --no-hardlinks /workspace /tmp/t2202-integrated
git -C /tmp/t2202-integrated checkout --detach 242a53a11d3283dc1571d28c8f40e1784a227419
test "$(git -C /tmp/t2202-integrated rev-parse HEAD)" = 242a53a11d3283dc1571d28c8f40e1784a227419
cp /tmp/t2202-delivery/client.rs /tmp/t2202-integrated/crates/modsec/examples/t2202_pair.rs
(cd /tmp/t2202-integrated && cargo build --locked -p modsec --example t2202_pair)
c++ -std=c++17 /tmp/t2202-delivery/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2202-delivery/native
python3 /tmp/t2202-delivery/run.py after-reproduction /tmp/t2202-integrated
python3 /tmp/t2202-delivery/compare-integrated.py
```

The final comparison command analyzes the saved actual `after-242a53a` observations; change that script's directory name to analyze a separately named reproduction. `run.py` itself produces paired equality summary for the supplied output directory. Commands with exact argv/cwd/exit codes, raw stdout/stderr and OBS projections are in `after-242a53a`. Build logs and allowlisted compiler, platform and pkg-config versions are integrated-* files. Existing reports describe normalized projection and original public-example provenance. Projection is ordered transaction/phase/rule ID/message/logdata, not exact wording of native diagnostic log prefixes; raw records remain available. No full environment collected.

## Limits and continuity

The runtime /tmp files again did not survive between turns. Restored prior source-only artifact `c4e5ad09-e06b-4c6c-b6ff-b5b520ec5719`, SHA256 `2090c50de9da062fe2b20d5eda262d8ba02b0980b8a50f07c382888133826ca3`, and verified its manifest before use. No fixture/client regeneration. Thus cross-turn continuity is exact bytes, NOT identical physical inodes across turns; identical physical files were used within every measured pair. Current scratch paths are /tmp/t2202-delivery and /tmp/t2202-integrated. Archive makes this reproducible despite disposable filesystem resets.

Consumer build PASS and paired measurement execution PASS do not make both equality assertions pass. No integration tests, production acceptance build, Clippy, formatting or Safety checks performed here; author owns those distinct checks and permanent regressions. This finite scope does not establish overall engine compatibility. Source/data archive excludes compiled binaries, checkout and target artifacts. Primary product checkout remains untouched.
