# T-1699 participating-design pairing, 2026-12-16

This is author-side measurement, NOT independent verification or review. No product code, tests, lockfile, primary checkout or native library was edited. Only synthetic offline fruit-labelled phase-1 pass/log examples were executed. No instrumentation, network, intervention calls, unsafe testing or security testing. No binaries are shared.

## Immediate answer

There IS a real missing-TX label residual on **actual PR #874 head a4147a006766c2c12ec2142171c42f9187059b43**, also present on the assigned previous revision **63cd645f76700a19b2e228406216653e611689d5**. Actual compiled worktree rev-parse outputs are current-sha.txt and prior-sha.txt. These are not stale T1637 historical Rust rows. The public comment #853 / #7763058518 described the same outcome, but its source artifact `1443101b-4b05-42d9-b49b-ba92f853230c` returned `artifact unavailable` to this agent. No claim of exact rerun of its four unavailable larger original files is made.

`six/min-none.conf` is the literal minimal text printed in that comment:

```apache
SecRuleEngine On
SecAction "id:977201,phase:1,pass,log,msg:'%{TX:never}'"
```

`six/min-after.conf` adds `SecRuleUpdateActionById 977201 "msg:'apricot-update'"`. Both native and both Rust revisions accept both. On each fresh HEAD/OPTIONS/HEAD transaction, native retains zero events; both Rust revisions retain ordinal 0, ID977201, empty message, empty data. TX:never is directly observed absent, not present-empty. This result was sent immediately to author agent-4062 and Driver before completing the matrix.

The four `six/reconstructed-large-{none,before,after,split}.conf` files are explicitly NEW reconstructions with ordinary initializer, TX writes and later conditional readbacks. All four reproduce the public symptom: native ordered records are `977202|present|picked=[]`, `977203|empty|`, `977205|seed-control|`; both Rust revisions insert `977201||kept=[]` first. Later records and direct measured TX values agree in these four. Both builds still write picked as present-empty, empty as present-empty, fruit as kiwifruit, and never stays absent. Thus omitting the event must NOT omit these actions or readbacks. Input `six/input.txt` is HEAD, OPTIONS, HEAD on /orchard, HTTP1.1; each transaction has two phase-1 calls. These four are not advertised as byte-identical originals.

## Complete shared physical matrix

Native baseline `native-baseline/` is reused unchanged from artifact ed4803d9-5b14-4b12-aad3-e80e6caa0bea (archival executable removed here). It retains the unchanged local v3.0.17 public C++ client source, exact fixtures, inputs, raw outputs, commands, source/tarball comparison, license/advisory limits and allowlisted environment. All Rust runs performed in this turn consume those SAME physical files, not equivalent strings. Baseline scope: 216 matrix files plus six GET-to-fresh-POST lifecycle invocations; three states (absent/present-empty/apple), six declarations (bare/prefix/suffix/repeated/mixed/literal-empty), three kinds (SecAction/matching SecRule/nonmatching SecRule), four updates (none/constant/bare/wrapped).

Including six new missing-TX files, there are **228 configuration invocations per engine/revision: 192 accepted and 36 explicit-empty-msg load rejections**. All three load decisions agree. 462 NEW client invocations (228 per Rust revision + six native), every process exit zero, plus 222 reused native baseline invocations. Rust load failures deliberately print LOAD rejected and return zero; do NOT count exit zero as load acceptance. The 36 errors remain recorded, not suppressed. No runtime errors occurred in any accepted call (780 phase calls per engine/revision: 744 baseline +36 new). All native phase calls return1 and all Rust calls return Continue. Return codes are recorded, not treated as sufficient parity evidence.

All 228 normalized current and previous Rust rows are identical, including all calls and measured six TX keys. For accepted first calls, ordered retained (ordinal, ID,msg,data) AND measured TX state match native on 126/192. The other 66 are retained explicitly:

* 12 baseline cases (absent TX, bare/repeated/mixed SecAction, four ordinary update forms) add an empty source event in Rust; six new missing-TX cases do likewise.
* 60 baseline SecAction cases also show **separate RULE:id source-setvar metadata difference**: native sourceid is present-empty; Rust sourceid is `94001`. Their later94002 logdata/readback therefore differ. This includes nonempty and prefix/suffix controls and is not evidence those source messages are wrong. Native SecAction RULE:msg remains empty in source effects; ordinary updates do not change it. Source logdata reads empty source RULE metadata on both. This is a distinct metadata finding, not a request to expand this label repair without coordination.
* Present-empty bare/repeated/mixed SecAction declarations omit the source event on both. Prefix/suffix and apple/nonempty declarations retain their actual declaration expansion on both, despite ordinary msg updates. Matching SecRule retains empty-label source events; conditional miss omits both source record and source TX writes. No blanket empty-message removal is justified.
* Repeat phase calls are **not parity**: native appends another retained sequence, Rust returns the same retained list without appending. This observation is visible in every raw call; comparison.tsv deliberately labels FIRST-call equality only, while normalized.json retains EVERY call. This is not hidden as first-call parity. The initializer resets its fields each call, so measured write values remain stable for this arrangement.
* Fresh transactions start with zero records and all six measured TX keys absent, including the final HEAD in new files. GET then fresh POST lifecycle cases show no matched SecRule effects on the miss transaction. Initial state and all later reads are retained.

Native host callback records were measured in the baseline and equal retained native records in order. Rust measurements use public messages() after each call, NOT an observer callback; Rust observer timing is unmeasured. Host phases differ in API representation (native setup connection and URI explicitly, Rust Request builder supplies matching addresses/method/URI/protocol); neither runs later body/response/logging phases.

## Reproduce

Extract source-only bundle in scratch. Repository must contain both pinned revisions. `/tmp/pair1699-current`, `/tmp/pair1699-prior` must not already exist. Run `bash reproduce.sh /workspace`. It creates detached worktrees, copies ONLY the public example `pair1699.rs`, builds native client against unchanged installed v3.0.17, replays native baseline, and executes Rust with:

```sh
CARGO_TARGET_DIR=/tmp/target1699-current RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example pair1699 -- CONFIG INPUT
CARGO_TARGET_DIR=/tmp/target1699-prior RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example pair1699 -- CONFIG INPUT
```

Normal Cargo environment; no offline argument, no network traffic exercised. Distinct target directories prevent prior/current build confusion. Public native `processURI` order is URI, method, version. New native source client.cpp reads ALL input rows, extends direct key readbacks, and still uses only public unchanged-library APIs; baseline client remains unchanged in native-baseline/client.cpp. Full compile commands and script source are retained. `python3 normalize.py; python3 assert_measurements.py` reconstruct normalized records/comparison and check the measured outcomes. Normalization excludes native runtime version, nondeterministic diagnostics, callback duplication and native setup text only from comparison; all raw text is retained. IDs/msg/data/ordinals, load admission, every phase return and common TX presence/bytes remain in normalized.json. All measured strings are ASCII fruit labels, so JSON/C++ quoted parsing is lossless here. This is not a generic byte-normalizer.

## Checks, limitations, provenance

* Native compile `c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity)` passed; native-build.log.
* Each exact Rust revision compiled and ran `cargo run --locked -p modsec --example pair1699`, RUSTFLAGS=-D warnings, dev profile, separate targets. Initial build logs and every invocation stderr retained. No dependency changes.
* Measurement assertion and normalization checks passed (assertions.txt). Bash syntax checks passed for run.sh/reproduce.sh. No workspace build/test, Clippy or formatting was run in this study, and none is claimed. These are participating measurements, not engineering acceptance checks or independent tests.
* Only allowlisted version/compiler/build/path metadata was collected, not a process environment dump. Cargo.lock hashes, revision IDs and native source/licensing/local advisory checks retained. No online advisory query; no exhaustive advisory claim. Neither cargo audit nor cargo deny is required or run. No dependencies added, updated or admitted here.
* No project-authored unsafe/FFI object was changed by this study. Author must assess whether their eventual implementation indirectly affects any such object; this evidence is NOT §6.4 verification.
* No audit/error-log equality, arbitrary templates/collections, chains, extensions/error contracts, bodies, persistence, concurrency, official/CRS/random-volume/performance or broad compatibility claim. No Gap closure or merge recommendation.
* No edits/commits in primary checkout. Author owns product fix, permanent regression/evidence in Git and the actual corrected-revision pairing. This report covers only the exact two SHAs above.

## 中文摘要

这是参与设计者的实际双端测量，不是独立复验。实际编译的 a4147a0 与之前63cd645在全部228个配置上的规范化结果相同。缺失TX（不是存在但空）声明消息的最小例在原版省略事件，而两个Rust版本仍保留空事件；普通msg更新不改变此结果。已即时告知作者和Driver。原始四个较大配置的公开存档无访问权限，因此明确标为新构造的四个同类例，不能冒称原文件复跑。

192组接受、36组显式空msg加载拒绝；没有掩盖加载错误。共享同一物理规则/输入文件，保留全部原始输出、源码、命令、版本、有限环境及规范化记录。首次调用的完整消息和六项TX读值仅126/192相同，其他差异完整保留：缺失消息的额外事件、SecAction RULE:id读值和后续日志数据、重复阶段调用的累计消息差异。前后缀/非空声明、存在但空TX、匹配/不匹配SecRule以及新事务控制均实测。不能为了省略消息而丢弃TX副作用；新构造较大例的后续三条消息和TX写值两端一致。

未修改仓库/原版库，无网络、插桩或安全测试，不共享二进制。不声称工作区测试、Clippy、格式化、扩展错误契约或§6.4验证。作者负责修复后精确版本对照及Git中永久保留。复现运行上述reproduce.sh，再运行normalize.py和assert_measurements.py。

## Additional empty-ARGS boundary and existing regression reconciliation

The first corrected workspace test run exposed an existing test expecting a retained SecAction record when `msg:'%{ARGS:fruit}'` expands empty. Before changing that test, the same physical `client.cpp` public C++ consumer was compiled against the installed unchanged v3.0.17 and run on `args-empty-control.conf` with two fresh GET `/quince` rows. Native load returned 1, both request-header calls returned 1, and there was no callback or retained record; `TX.fruit` was absent. A paired nonempty prefix control (`msg:'fruit=%{ARGS:fruit}'`, same empty ARGS) retained `977221|fruit=|` on both calls. Configurations, input, source, exact command, raw stdout/stderr, observations, and SHA-256 are in `args-*-control.*` / `args-control-*` files. The existing Rust logdata regression now uses the nonempty prefix so it continues asserting ARGS-derived empty logdata, TX writes, and downstream events without expecting an empty SecAction event native omits. The permanent event regression independently asserts absent-ARGS omission while preserving the action's TX effect and later witness; this does not weaken event ordering or the nonempty-template/logdata controls.

The initial workspace test failure on this reliable preexisting expectation was therefore a real compatibility conflict, not hidden or suppressed. The focused corrected Rust tests passed afterward; the full locked workspace run is repeated on the final checkpoint and reported separately.
