# T-2250 exact requested checkpoint comparison

Participating Designer agent-5325: author evidence, NOT independent verification/review.

Actual BEFORE fork: `0ae7ec1ad6fd6aff7562a0c217ba2e10e0f8afd9`.
Earlier AFTER: `6ca1befefe98e460f4d45251a44b57249cd65d74` (files now labeled after6ca1).
Requested and actually measured AFTER: `df485cb090cbeddb4064fa321d08456b7628870c` (files labeled after).
Clean disposable source clone `/tmp/t2250-df485-5325`, HEAD/clean status asserted before copying scratch client. Primary product untouched; no implementation commits or instrumentation.

## Results

* Locked Rust public-client build with `RUSTFLAGS='-D warnings'`: PASS, 17.24s, stable dev unoptimized debug. Native C++17 client freshly compiled: PASS. Build logs retained separately.
* All three Rust/native fixture executions exit0. Public statuses: native1; Rust Ok(Continue). Comparison controls PASS, including public positive/negative, method/URI, values-only and fresh-negative controls.
* Public exact224700–2 reproduction: AFTER/native final224700,224701, exact ordered message/logdata parity. BEFORE Rust224700,224702. Negative empty on both.
* Both broader matrices still DIFFER: each native1680/Rust1646 cumulative records; BEFORE796 keyed differences(576final); earlier AFTER753(544final); requested AFTER753(544final). Snapshots repeat messages, not distinct cases. All three requested AFTER Rust stdout files byte-identical to earlier AFTER stdout; this is measured, not inferred from source.
* Original `assert_controls.py after`: FAIL at first combined-bare-last assertion. This failure is an actual behavioral difference; not a build or client failure. Native assertions pass before Rust assertion is reached.
* Query upper,mixed,lower, body reversed: rule225009 native `ARGS_NAMES:rambutan=rambutan`, Rust `ARGS_NAMES:RAMBUTAN=rambutan`. Native later exact witness225013 is absent Rust, Rust225012 is extra. Combined bare still first instead of last successful original spelling.
* Literal225033 native `ARGS_NAMES:RAMBUTAN=rambutan`, Rust `ARGS_NAMES:RamBuTan=rambutan`; native later witness225036 versus Rust225035. Literal225051 no transform, middle-only operator success: native `ARGS_NAMES:RamBuTan=RamBuTan`, Rust `ARGS_NAMES:rambutan=RamBuTan`. Literal selector text is not original source identity. GET/POST literal and altered Lychee controls remain different. Full ordered observations retained.
* Pre-existing explicit ARGS_GET value-prefix differences remain visible and distinct; no proposed unrelated scope expansion.

## Environment and provenance

Fresh native reexecution used installed unmodified v3.0.17 public `tx.m_rulesMessages` and `processURI(uri,method,version)`; Rust `tx.messages()`. Native freshly measured stdout equals retained BEFORE native stdout for all fixtures; raw stderr retained. Official archive hash verified;481 source/header files match archive; installed library equals official build-tree library. Allowlisted versions, flags, paths and optional components in provenance.df485.json; no environment dump.

Physical-file limitation: turn reset again removed /tmp files. Source bundle82461b37-a83d-4d6a-9746-1e4c3b965d4f was restored; every original source/input manifest hash matches BEFORE, verified locally. Original inode continuity is unavailable and NOT claimed. Both engines consumed the same restored physical rule/transaction files; physical-inputs.df485.json records current inodes/hashes. Do not rerun generate.py over preserved files.

## Reproduce

Extract combined source-only archive in /tmp, then:

```sh
git clone --shared --no-checkout /path/to/repository /tmp/t2250-df485-5325
git -C /tmp/t2250-df485-5325 checkout --detach df485cb090cbeddb4064fa321d08456b7628870c
bash /tmp/t2250-pairs-5325/reproduce.sh /tmp/t2250-df485-5325 df485cb090cbeddb4064fa321d08456b7628870c after
p=/tmp/t2250-pairs-5325
for x in public matrix altered; do
 /tmp/t2250-native-5325 "$p/$x.conf" "$p/$x.tsv" > "$p/$x.native-df485.raw" 2> "$p/$x.native-df485.stderr"
 cmp "$p/$x.native.raw" "$p/$x.native-df485.raw"
done
python3 "$p/compare.py"
python3 "$p/assert_controls.py" after # expected FAIL at this endpoint
python3 "$p/provenance.py"
```

Before/earlier-after commands and source provenance in REPORT.md and AFTER6CA1-REPORT.md. Shared client source, rules, transactions, raw and normalized ordered records, detailed comparisons, build logs and versions retained. Hex normalization preserves all message/logdata bytes, order, rule and transaction association; numeric API status representations are retained separately. No full stderr/audit-log parity claim. Records screened: synthetic fruit labels, ordinary logs and compiler diagnostics only.

Finite benign pass/log fixtures only. No corpus, traffic, intervention calls, security work, unsafe assessment, suites, Clippy, formatting or coverage performed. These are author-support observations only; no global compatibility or safety claim.
