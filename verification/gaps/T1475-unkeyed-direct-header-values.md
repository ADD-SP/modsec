# T-1475 — unkeyed direct header values: paired evidence and follow-up

## Scope and attribution

Semantic-difference record for ordinary unkeyed DIRECT selectors over request/response header values, their original matched names, and later TX action observations. This is participating author/designer evidence supplied by agent-3542, not independent verification. Public trigger: ModSecurity issue/PR #764 comment 7756247239, rule 113, AB (`X-Fruit-Stand: apple` then `x-Fruit-Stand: pear`). Comparison source is the installed, unmodified ModSecurity v3.0.17 and Rust BASE `5db07e1b7d3923ae5259ce32b420a0d82836f372`; the result captures after the implementation commits `95579231` and `cf4acb12` are represented by this record's regression coverage, not by the archived paired execution.

Evidence files are in `T1475-evidence/`: `original/` preserves checked-in T1435 sources, fixtures, and historical raw outputs (inspected, never executed); top-level C++17 and Rust clients, shared rules, ordered inputs, both raw outputs, stderr, commands, environment, hashes and original/minimal reports preserve the new same-file comparison. The public issue AB reconstruction is case `AB`. No archived binary or script was run. The clients were freshly compiled and executed locally against synthetic transactions only.

## Finding and current implementation

The bounded comparison showed native retains the last matching value within a case-insensitive header-name group (AB => pear), while BASE Rust retained apple for both request and response direct predicates. Later TX storage was pear in both Rust request and native; response TX remained apple in Rust BASE. Thus retaining an observation and the value written by actions are distinct behaviors and must both be tested. After commits `95579231` and `cf4acb12`, the response and request unkeyed direct paths both retain the final matching candidate in supplied candidate order. The request-path behavior was already present; this follow-up adds its missing direct regression rather than changing shared logic. See paired outputs for all cases; do not infer general cross-group order from a single unordered-map iteration result.

Cases include repeated case variants (AB, BA, reversed, ABA, AA in both orders), interleaving one other label, missing, fresh, and unique controls. Fruit-only, broad, exact apple/pear predicates exercise pass/log labels and later TX effects. Native names preserve the selected original spelling. The interleaved broad result may be from another group; no arbitrary cross-group order guarantee follows. The evidence does not test keyed selectors, dotted text, bare NAME interpolation (#775), #778 keyed spellings, selector unions/positions beyond tested paths, chains, capture/persistence, other phases, or non-ASCII values.

## Reproduction and checks

See `T1475-evidence/commands.sh` and exact environment/build logs. The native C++17 client used `pkg-config modsecurity` for installed v3.0.17. Rust compiled the standalone client against locked workspace build artifacts. Both clients used the exact same `shared.conf` and `inputs.tsv` paths; outputs are unmodified in `native.raw` and `rust.raw`. The original fixture/output is retained separately. The report in `T1475-evidence/REPORT.md` records build limitations and tool outcomes. No product change, audit, collision study, instrumentation, stress, or traffic was involved.

## Permanent regression / status

The response regression is in `crates/modsec/tests/response_headers_matched_name.rs`; the direct request regression is `unkeyed_request_header_direct_selection_retains_last_matching_candidate` in `crates/modsec/tests/request_header_candidate_setvar.rs`. On PR head `5d13083beef300eb7a59ac32be562228bd870692`, AB retained pear and `REQUEST_HEADERS:x-fruit`; BA retained apple and `REQUEST_HEADERS:X-Fruit`. TX saved values and a later exact-value rule were asserted. `cargo test -p modsec --test request_header_candidate_setvar` passed (2 tests). This is author self-test, not independent confirmation. Paired participant evidence on cf4acb1 also reported matching request results; see `T1475-evidence/REPORT.md`. Keep the behavior limited to ordering within each same-name group; do not change across-group iteration, keyed priority, or unrelated interpolation semantics. Status: partially addressed by this PR; independent fixed-version verification remains required under FAST §5.1.

---

# T-1475 — 无键直接请求/响应头值：对照证据与后续事项

## 范围与归属

本记录针对普通无键 DIRECT 选择器读取请求/响应头值、原始匹配名称及后续 TX 动作观察的语义差异。证据由参与设计的作者 agent-3542 提供，不是独立验证。公开触发依据为 ModSecurity #764 评论 7756247239、规则 113、AB（`X-Fruit-Stand: apple` 后接 `x-Fruit-Stand: pear`）。对照对象是未修改的已安装 ModSecurity v3.0.17，以及 Rust 基线 `5db07e1b7d3923ae5259ce32b420a0d82836f372`；本记录的回归覆盖关联实现提交 `95579231`、`cf4acb12`，但归档的成对运行并非在这些修复后执行。

证据位于 `T1475-evidence/`：`original/` 保留已检查但从未执行的 T1435 已签入源码、夹具和历史原始输出；顶层 C++17/Rust 客户端、共享规则、有序输入、双方原始输出、stderr、命令、环境、哈希及原始/最小化报告保存了新的同文件对照。公开问题 AB 重建对应 `AB` 用例。归档二进制和脚本均未运行；两个客户端均为新编译，仅运行本地合成事务。

## 发现与当前实现

有限对照显示，官方在大小写不敏感的同名头组内保留最后一个匹配值（AB 为 pear），而 Rust 基线的请求和响应直接谓词均保留 apple。Rust 请求后续 TX 存储为 pear，与官方相同；但 Rust 基线响应 TX 仍为 apple。因此，保留的观察结果和动作写入值是两个独立行为，必须分别测试。提交 `95579231`、`cf4acb12` 后，请求和响应无键直接路径均保留按候选顺序最后匹配项。请求路径原本已有该行为；本次补充缺失的直接回归，不改动共享逻辑。所有用例见成对输出；不能根据一次无序映射遍历推断跨组顺序。

用例包括重复大小写变体（AB、BA、反序、ABA、两种 AA 顺序）、插入一个其他标签、缺失、新事务和唯一标签控制。宽泛、fruit-only、apple/pear 精确谓词用于测试 pass/log 标签和后续 TX 效果。官方名称保留所选头的原始拼写。交错输入的宽泛结果可能来自另一组；证据不保证跨组顺序。未测试 keyed selector、点号文本、#775 裸 NAME 插值、#778 keyed spelling、未覆盖的选择器组合/位置、链、捕获/持久化、其他阶段或非 ASCII 值。

## 复现与检查

具体命令和环境见 `T1475-evidence/commands.sh` 及配套构建日志。官方 C++17 客户端通过 `pkg-config modsecurity` 链接已安装的 v3.0.17。Rust 使用锁定 workspace 构建产物编译独立客户端。双方使用完全相同的 `shared.conf`、`inputs.tsv` 路径；`native.raw`、`rust.raw` 保存未经修改的输出。原始夹具/输出另行保留。`T1475-evidence/REPORT.md` 记录构建限制和各项工具结果。没有产品改动、碰撞分析、插桩、压力测试或流量。

## 永久回归与状态

响应回归位于 `crates/modsec/tests/response_headers_matched_name.rs`；请求直接回归 `unkeyed_request_header_direct_selection_retains_last_matching_candidate` 位于 `crates/modsec/tests/request_header_candidate_setvar.rs`。PR head `5d13083beef300eb7a59ac32be562228bd870692` 上，AB 保留 pear 与 `REQUEST_HEADERS:x-fruit`；BA 保留 apple 与 `REQUEST_HEADERS:X-Fruit`。断言了 TX 存储值及后续精确值规则。`cargo test -p modsec --test request_header_candidate_setvar` 通过（2项）。这是作者自测，不是独立确认。参与设计方在 cf4acb1 上的成对证据也报告请求结果一致，见 `T1475-evidence/REPORT.md`。实现范围应限制为同名组内顺序；不得改变跨组遍历、keyed 优先级或无关插值行为。状态：本 PR 已部分处理；仍须按快速阶段 §5.1 对固定修复版本进行独立验证。
