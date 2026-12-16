# T1539-NOMATCH-PUBLIC-001 — 公开 SecLang 操作符选择

- 类别/状态：语义差异；本次已修正，等待独立复验。
- 范围：仅限公开 `SecRule` 操作符选择。直接 `StringOperator::NoMatch` 和 UNIT 回放的 `noMatch` 操作保持不变。
- 发现来源：合并后的 PR #802，提交 `ed790850fe2d8992abd427058f2dec7fe7f65290`，公开评论 [7758182715](https://github.com/ADD-SP/modsec/pull/802#issuecomment-7758182715)，其中保存了原始配对证据包及精确夹具。配对客户端将同一物理夹具分别交给 Rust 和未经修改的本地 ModSecurity v3.0.17。
- 参照：官方 ModSecurity v3.0.17 Linux 版本，`/usr/local/lib/libmodsecurity.so.3`；官方源码包 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。源码检查未在 `seclang-scanner.ll` 找到 `noMatch` 词法符号；内部操作符实例化不代表公开语法注册。

## 四规则区分输入

引擎开启、请求体访问开启、审计关闭，事务为 `GET /textile-check`、`Host: synthetic.local`、`X-Textile: @noMatch linen`：

```apache
SecRule REQUEST_HEADERS:X-Textile "@noMatch linen" "id:815391,phase:1,pass,log,msg:'negative textile',setvar:TX.label=rejected"
SecRule REQUEST_HEADERS:X-Textile "!@noMatch linen" "id:815392,phase:1,pass,log,msg:'positive textile',setvar:TX.label=accepted"
SecRule TX:label "@streq accepted" "id:815393,phase:2,pass,log,msg:'accepted readback'"
SecRule TX:label "@streq rejected" "id:815394,phase:2,pass,log,msg:'rejected readback'"
```

原始配对报告中的五规则夹具另有普通 method/URI 控制规则（ID 815390、815395）；上面是四条区分规则。另测双值（`@noMatch linen`、`satin`）、缺失/空 header 和新事务。

## 观测及修正

原始公开配对报告中，label 输入的原版有序 ID 为 `815390,815391,815394,815395`；修正前 Rust 为 `815390,815392,815393,815395`。原版记录负向 textile 规则和 phase-2 rejected 回读；修正前 Rust 记录了取反规则和 accepted 回读。两个 header 值时，原版还会记录 815391，修正前 Rust 不会。两端均无干预，说明仅比较状态码会漏掉差异。

根因：Rust 将所有以 `@` 开头的名称都当作显式操作符，包括 `@noMatch`；v3.0.17 公开扫描器未注册该名称，因此带引号文本按隐式 Rx 模式处理。此修正仅在受支持内置操作符或已注册扩展存在时才识别显式操作符；仅针对已实测的此名称。不对夹具标签或 ID 做特殊判断，也不把未知名称作为操作符接受。永久测试覆盖匹配/不匹配标签、多值、空/缺失值、取反、有序日志和后续 TX 读取。修正后 Rust 对单值、双值、空值、缺失值分别预期为 `815390,815391,815395,815394`；`815390,815391,815392,815395,815393`；`815390,815392,815395,815393`；以及仅控制规则。

直接组件的常量假行为仍由 `operators::tests::no_match_uses_the_shared_constant_false_predicate` 和 UNIT 回放测试 `no_match_component_dispatch_uses_shared_operator_for_fruit_bytes` 覆盖。

## 复现

- Rust 永久复现：`cargo test -p modsec --test unconditional_match --locked unregistered_nomatch_spelling_is_a_public_regex_operand`。
- 原始 native/Rust 配对源码、共同夹具、输入、原始输出、构建信息和命令见 PR #802 评论 7758182715。上面的四规则是公开最小核心，不应称为此前六规则场景。
- Rust 修正前结果及 native 参照结果如上；本次 Rust 修正后结果由回归测试验证。原版参照源码/客户端未修改。未执行真实流量、语料或插桩。


## 修复后配对复现

作者侧复现（非独立验证）源代码归档：artifact `270965c6-95b6-4724-809d-c7a68475c191`，SHA-256 `9a9e1a8fb79269aca324726fc6c527e73b12d35267203e614e927fe3a3a13b19`；原始公开证据见 [#802 评论 7758182715](https://github.com/ADD-SP/modsec/pull/802#issuecomment-7758182715)。Rust 与未修改的本地 v3.0.17 C++ 客户端使用同一物理 `four.conf` 和 `inputs.tsv` 编译运行：两个已公布标签案例、`linen`、`linen+satin`、空值、缺失值、新事务 `velvet` 和新事务缺失值（8 组配对）。16 次运行在规则 ID 顺序、日志/消息及 phase-2 TX 回读上均一致。单标签先在 phase 1 执行 815391，再由 phase 2 的 815394 读取 `rejected`；双值依次执行 815391、815392，随后 phase-2 815393。空值匹配 815392 后执行 815393；缺失值不匹配标签规则。新事务复现相同结果且无状态泄漏。另行六规则邻接控制先执行 phase-1 815390，最后执行 phase-1 815395，再进入 phase 2。原生端接受 4/6 条规则、无错误、phase 返回 1 且无干预；Rust 接受并继续。归档含源代码（无二进制）、夹具、原始输出、规范化 JSON、对照表、命令和运行环境元数据。该复现补齐先前审查指出的修复后配对运行缺口；独立审查仍待完成。无实时流量、全量语料或插桩。

## 当前提交配对复跑与证据归属

作者 agent-3685 在任务 SHA `ac49cec74ec3a23d14c62922b79b0036accea4ed` 上重新运行所提供的 Rust 与公开 C++ 客户端：双方使用同一物理四规则 `four.conf` 和 `inputs.tsv`，并同样配对运行独立六规则 `adjacent.conf`。四次构建/运行均退出 0。本地原生客户端使用未经修改的已安装 ModSecurity v3.0.17（`pkg-config --modversion modsecurity` 为 `3.0.17`；官方源码包 SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`）。原始 stdout/stderr、输入、客户端、规范化与对照表保存在 `T1539-NOMATCH-PUBLIC-001-evidence/`；命令及范围见 `CURRENT-RUN.md`。每个夹具 8 个有序事务均匹配 ID/消息文本（共 16 组），包括原公开标签、取反、空/缺失/新事务、普通邻接控制及后续 phase-2 TX 回读。四规则单标签结果为 `815391,815394`；双值为 `815391,815392,815393`；空值和普通单标签为 `815392,815393`；缺失值无规则消息。邻接 method/URI 控制在 phase 1 按规则位置输出，再出现 phase-2 消息。

初始修复后配对源码证据由 Designer 参与者 agent-3704 提供，artifact `270965c6-95b6-4724-809d-c7a68475c191`（SHA-256 `9a9e1a8fb79269aca324726fc6c527e73b12d35267203e614e927fe3a3a13b19`），独立保存在 `evidence/participant-designer/`，并非本作者产物。两份证据均链接至原始公开 PR #802 评论 7758182715。本次为作者侧复跑，不是独立验证。范围仅限这些合成标签和两个夹具；未测其他语法/操作符、语料、外部流量、插桩、审计、响应、持久化或干预行为。
