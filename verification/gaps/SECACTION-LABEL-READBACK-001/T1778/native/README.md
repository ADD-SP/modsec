# T-1778 author-side native measurement (not independent verification)

Measured unchanged installed public ModSecurity v3.0.17 in /usr/local; Appendix-A tarball SHA matches. No repository edits, instrumentation, live traffic, external targets, attack inputs, or production linkage. Synthetic fruit labels only. Source executable client is native.cpp; no compiled executable is archived.

## Reproduce
Extract archive contents into /tmp/t1778-native. Compile from inspected source:

    c++ -std=c++17 -Wall -Wextra -Werror /tmp/t1778-native/native.cpp -o /tmp/t1778-native-client $(pkg-config --cflags --libs modsecurity)
    /tmp/t1778-native-client uri matrix /tmp/t1778-native/fixtures/*.conf > raw.stdout
    /tmp/t1778-native-client inline matrix /tmp/t1778-native/fixtures/*.conf > inline.stdout
    /tmp/t1778-native-client uri original /tmp/t1778-native/original/*.conf > original.stdout
    /tmp/t1778-native-client inline original /tmp/t1778-native/original/*.conf > original-inline.stdout

uri means RulesSet.loadFromUri; inline means read SAME file bytes and RulesSet.load(bytes, path). Both complete raw projections are byte-identical in measured runs (matrix and individual original/context calls). native.cpp expects the two mode words before file arguments. original mode uses GET, POST, GET, GET; matrix uses PATCH throughout. Both use X-Fruit loquat, quince, absent, loquat, fresh transactions on each reused ruleset. URI /basket and HTTP 1.1. No body bytes. All setup/phase calls recorded, followed by public retained messages; callback records recorded as delivered. TX public resolveFirst copy/follow/label snapshots distinguish missing and empty. All fields hex encoded losslessly; no random/time normalization required. Raw files record exact input bytes.

## Results
245 matrix files, 243 accepted, two rejected; 972 transactions PER loader. Duplicate matching-phase defaults and literal msg:'' reject. Duplicate standalone SecAction ID accepted (not presumed duplicate error; outside repeat-declaration implementation scope).

Late phase-1 nolog suppresses inherited phase-1 SecAction 973301 retained AND callback; late log emits. Before/after results agree in these ordinary inherited cases. Explicit log/auditlog emit even against nolog; explicit nolog/noauditlog suppress even against log. Phase-1 default does not suppress phase-2/3/5 SecAction; a phase-2 nolog default does not suppress phase-1 source. Omitted and present-empty expanded msg omit source events even under log. Native TX.label seed via standalone RULE.logdata creates present-empty; no assumption that literal empty msg is accepted. Every accepted matrix transaction records retained==callback in order, every measured phase returns 1, fresh TX members all missing, fourth transaction reproduces first. Positive loquat conditional reader 973310 fires; quince and absent negatives omit it. GET negative control 973392 never fires in matrix. Source SecAction remains unconditional; conditional negative does NOT mean source should not execute. TX.copy=quince and follow=loquat survive source suppression and later phase readers observe them; phase-2+ source naturally is not yet visible at phase 1. Phase-5 source runs after phase-3 readers.

The exact four-line file supplied by author is original/default-after-nolog-p1-inherit.conf. It accepts (load count 3), emits no events on either loader across all four method transactions. Its SecRule readers also inherit nolog, so no-events alone cannot prove they matched. Separate On/context-prefixed variant preserves original lines and likewise accepts with no events. Matrix explicit-log readers provide observable positive/negative controls. The historical public 973301 loquat-source/quince fixture was unavailable as an artifact; fixtures/default-after-nolog-p1-inherit.conf is a documented-description reconstruction, NOT a claim to original historical bytes. Author must retain historical source if accessible. Matrix ordinary filename counterpart has identical reconstructed bytes.

## Check ledger, provenance and limits
Native build: c++ -std=c++17 -Wall -Wextra -Werror, passed. Final six measurement commands: exit 0; stderr empty. Both pairwise loader comparisons passed. summarize.py assertions passed (972 transactions, ordered channel equality, fresh state, repeat equality, phase returns); results.json preserves decoded records. Rust build/tests/Clippy/format/coverage not performed or claimed; author owns paired actual Rust before/after. No repo or dependency changes, no new Rust dependency release admission. No §6.4 Rust change assessment possible from native-only work; author must assess actual changed paths. No safety review claimed.

Native sources/licenses/advisories checked by public release archive hash, installed version/runtime/linkage, LICENSE Apache-2.0, supplied SECURITY policy and CHANGES published CVE notices (saved in published-native-notices.txt). No advisory exploitation or testing. Bounded source/provenance checks, not a comprehensive security audit or production clearance; cargo audit/deny optional and not run. Environment records only allowlisted versions, build settings, paths (no environment dump). No external error/audit sinks, intervention behavior, chains, ordinary SecRule inheritance changes, aliases, random/CRS/official corpus, or full parity/closure claims.

# 中文摘要
本证据仅为参与设计者对未修改本地 v3.0.17 的公开 C++ API 实测，不是独立复验。245 个合成果实标签配置中 243 接受、2 拒绝；每种加载 API 972 个新事务。相同物理文件经路径加载与文本加载的原始输出完全一致。后声明的同阶段 nolog 抑制独立 SecAction 的保留消息及回调；log 允许消息；显式控制优先。缺省或展开为空的消息不产生事件，TX 写入和后续读取仍保留。其他阶段默认不影响本阶段。重复阶段默认及字面空 msg 拒绝，而重复 SecAction ID 实测接受，不扩展重复声明语义修复范围。作者提供的原始四行配置完整保留，其读规则同样继承 nolog，因此无事件不能单独证明条件匹配；矩阵另用显式 log 读取规则区分正负输入。历史原始制品无法访问，重构文件不冒充历史原件。命令、源程序、物理配置、版本、原始结果和局限全部保留；不包含可执行二进制。未测 Rust，不声称全量兼容、关闭 Gap、安全证明或验收通过。

## Rust author-side before/after probe

The source-only `rust_probe.rs`, manifest template and lockfile, raw stdout, and exact shared config are retained next to this README. I wrote this short public-API consumer; no Designer script or binary was executed. The input SHA-256 is `9a60a7e7accf41ad320549cd2d590ad32fe39faefc167f7fca264cfbb9b9dda0` in both checkout copies. Base `82edd4b630c730319e76670b4de60cd4304a8ea7` output contains the source event `973301|loquat-source|quince`; updated Rust `0f0c07ea92c550929286aff3df7aef73fa60c289` suppresses that event while preserving `973390|method-quince|` and `973391|uri-quince|`. Both return phase1 `Continue`. This is an author-side one-fixture observation, not independent verification or broad parity.

Allowlisted environment: Linux 6.8.0-155-generic x86_64; rustc 1.100.1 (20ddd0171 2026-11-25); Cargo 1.100.0 (3acc79c0c 2026-11-05); stable debug build, offline dependency resolution, separate fresh `CARGO_TARGET_DIR`s. Reproduction from an extracted evidence directory: create a temporary crate from `rust-probe.Cargo.toml.template`, replace `REPLACE_WITH_CHECKOUT` with the respective checkout path, place `rust_probe.rs` at `src/main.rs`, use the preserved `rust-probe.Cargo.lock` as `Cargo.lock`, and run:

    CARGO_TARGET_DIR=/tmp/t1778-before-probe-target cargo run --manifest-path /tmp/t1778-probe/Cargo.toml --offline -- <same fixture path>
    CARGO_TARGET_DIR=/tmp/t1778-after-probe-target cargo run --manifest-path /tmp/t1778-probe/Cargo.toml --offline -- <same fixture path>

The respective raw stdout captures include Cargo's compiler/run lines and the probe's unnormalized public observations. Baseline and updated-source config bytes are SHA-256 identical. Native paired results in the preceding section independently use their own two public C++ consumers; no claim that the Rust probe replicates the complete 245-file matrix.
