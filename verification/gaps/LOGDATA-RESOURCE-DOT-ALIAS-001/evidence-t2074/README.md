# T-2074 participating-design measurements (not independent verification)

Fixed Rust BEFORE: 9ae61fb1b3fb7a57d2228d6de3eacae555402233 (actual task workspace.base).
Fixed Rust AFTER: 5e10218d50dd08867095a12f79d4363d7a02d446 (assigned initial PR #1015 head).
Native: installed unchanged public ModSecurity v3.0.17, runtime and pkg-config verified.
Release archive checksum matches mission Appendix A. See environment.txt.

These newly reconstructed clients and fixtures reproduce the observable public
#1007 review 6383360210 dot/colon issue, not the original author's exact client
or original physical input. Original public outcome was Rust InvalidMacro for
RESOURCE.label versus native success. Our dot.conf actually measures that
BEFORE error, later PreviousExecutionFailed, and native/AFTER label=quince.
No primary repository edits, instrumentation, intervention calls, traffic,
real-world policies, or secrets were used. All labels are synthetic fruit.

## Reproduce in scratch

Use the supplied kon-modsec:swarm-v2 image and a Git checkout containing both
fixed SHAs. This archive contains sources/data/text only, no compiled executables.

    git -C /workspace worktree add --detach /tmp/dot-before 9ae61fb1b3fb7a57d2228d6de3eacae555402233
    git -C /workspace worktree add --detach /tmp/dot-after 5e10218d50dd08867095a12f79d4363d7a02d446

Extract this directory to /tmp/dot-study, then:

    bash /tmp/dot-study/run.sh
    cd /tmp/dot-study && python3 compare.py

run.sh reads the checked-in physical fixtures; do NOT rerun setup.py, which is
retained only as the initial fixture-generation history. The final fixtures
include subsequent source-client corrections and added controls.
Every engine is given the SAME absolute physical path, e.g.:

    /tmp/dot-study/native /tmp/dot-study/fixtures/dot.conf
    /tmp/dot-study/rust-before /tmp/dot-study/fixtures/dot.conf
    /tmp/dot-study/rust-after /tmp/dot-study/fixtures/dot.conf

Native is compiled C++17 with installed pkg-config flags. Product libs and
consumer executables are built using separate before/after target directories,
normal Cargo --locked builds, RUSTFLAGS="-D warnings". Consumer locks are
generated offline from product locks; compare.py checks that every dependency
version/source matches its corresponding product lock. No source changes to
either product worktree. The first failed direct-rustc client build is retained
under preliminary; the external Cargo client supersedes it. An intermediate
Header::new client failure was fixed to public Header fields; all final clients
compiled successfully. Only final raw/ results are evidence: intermediate output
from a failed build was rejected and overwritten after successful rebuilds.
run.sh removes stale Rust executables before each build.

## Inputs and observable channels

Per fixture: load once, reuse rules for THREE fresh transactions in order.
GET /orchard/check HTTP/1.1; ordered X-Bucket = quince, fig, quince;
X-Empty present with empty bytes; no body bytes. Response 200 HTTP/1.1,
no headers or body bytes. Request and response body access enabled in ordinary
fixtures to execute all five phase rule lists. Native connection uses loopback
addresses and 12345/8080; Rust does not attach connection metadata (unused by
these rules). No network connections are made. URI API uses URI, method, version.
Client public phase calls and all returns/errors are retained. Native integers
are not treated as match evidence. Native m_rulesMessages (rule ID, message,
data, ordered tags) and Rust messages() are dumped after every phase, preserving
ordered cumulative records. Normalized JSON retains loads, returns and messages.
No intervention or audit sink observation; stderr is retained separately.
No claim of complete logs/host observability parity.

## Measured results

comparison.txt and normalized.json hold per-fixture results. Eleven supported
configurations agree native/AFTER in 33 transactions / 165 ordered snapshots.
Dot and mixed casing now read quince like colon, including all phases and later
RESOURCE:label match. BEFORE errors at phase 1, later phases retain typed
PreviousExecutionFailed. Colon, built-in REQUEST_METHOD, TX and unbound IP controls
are unchanged. Unstored RESOURCE.missing becomes empty only AFTER, matching native.

states.conf demonstrates unbound-before-binding empty; on first transaction
bound-before-assignment empty, later bound reads quince. Separate other=fig
is not confused with label. Phase-2 rebind selects independent fig scope, initially
empty; phase-3 assignment yields pear. Subsequent fresh transactions observe
quince in the original scope and pear in fig BEFORE their later assignments.
Unbound reads remain empty on fresh transactions. fresh-keys.conf measures
quince/fig/quince binding isolation and later phase-2 selector matches.
same-action.conf shows both dot and colon empty for an assignment in the same
initial binding action (not broadened by the alias).
empty.conf writes actual present-empty from the matched empty header; rule
907203 matches present-empty while missing rule 907204 does not. Dot and colon
both emit empty strings, distinct from proof of presence supplied by that rule.

Remaining controls are NOT passes or closed gaps:
- RESOURCE.label.part and RESOURCE..label: native accepts and emits empty, does
  not accidentally read label=quince; BOTH Rust revisions retain InvalidMacro.
- RESOURCE. empty member: native load rejects; Rust loads then InvalidMacro.
- FRUIT.label unknown family: both load reject (Rust typed Syntax).
- &RESOURCE:label count: native loads, Rust typed Unsupported on both revisions.
- initcol non-TX macro REQUEST_METHOD and REQUEST_HEADERS:X-Bucket:
  native executes, Rust InvalidMacro then PreviousExecutionFailed on both.
- unsupported-empty-assignment.conf: literal empty assignment rejected at load.
- unsupported-empty-macro.conf: native missing TX expands empty; Rust AFTER
  reaches MissingVariable("absent"), whereas BEFORE stops sooner on RESOURCE.label.
  This does not change the valid matched-header present-empty result.

Only the bounded ordinary alias/read behavior was studied. Dotted populated
member names, arbitrary family broadening, extensions, expiry clocks, dynamic
binding support, collection mutation parity, and corpus coverage are not established.
No independent conformance conclusion, regression-suite run, Clippy, formatting,
coverage, PR approval, or gap closure is claimed. Build and source-client
comparison outcomes are separately recorded. All final process statuses are zero
even for semantic load/runtime rejection because clients print those outcomes;
do not interpret process exit alone as compatibility.

## 中文摘要

这是参与设计的实测资料，不是独立复验。固定 BEFORE/AFTER 版本和原版
v3.0.17 使用同一份本地合成规则。普通 RESOURCE.label、混合大小写、空值、
缺失值、跨阶段和独立绑定读回在上述实测范围内与原版一致；旧版会报告
InvalidMacro。点号成员、空成员、动态 initcol 和计数等保留的限制不算通过。
复现需把目录放到 /tmp/dot-study，按上文建立两个干净 worktree 后运行
run.sh 和 compare.py；原始结果、命令、配置均保留。未使用插桩、干预调用、
网络流量或实际策略，未修改产品源码，也未宣称 Gap 已关闭。
