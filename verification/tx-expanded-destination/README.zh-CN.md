# 展开的 TX 目标名 — T2897

本文为作者自测证据。仍处快速迭代阶段，**§2.2 未满足**；Gap
`T2856-REG-EXPANDED-TX-NAME` 保持开放，等待独立审查和复验。

## 设计与范围

基线为 `64959e3d4ecbd8db89079f006cc0b59e92613892`；生产代码与测试提交
`15958cee6`，实测检查点 `4471a7d87443a83f97c672da219338565b3e439e`。
后续仅修复/扩展临时复现客户端、保存证据和文档。已与 T2896 RULE.msg
任务协调：其修改不同的求值位置和 RHS 解析器可见性，不构成依赖或逻辑重叠。

原校验器把展开后的目标名重新当成赋值语法，拒绝了来自请求头的普通标点
（包括等号）。原版扫描器还会吞掉宏结束符后的百分号 `}%`，除非 `%{`
开启下一宏（`seclang-scanner.ll:690–692`）。生成的 PEG 目标模板规则现于
展开前处理该语法；**替换所得数据不重新解析**。已解析规则成员名支持非空
可打印 ASCII（含空格），按 ASCII 大小写不敏感匹配并保留首次显示名。
展开目标支持隐式赋一、普通赋值及相对更新；空目标在适用 RHS 展开后不写入。
规则选择器、计数与 RHS 宏可读回这些名字；宏选择器内等号不是额外赋值操作。

宿主 TX API 仍严格校验标识符；字面赋值准入、额外等号拒绝和未支持目标错误
独立保留。非 UTF-8 或控制字节目标仍返回强类型 State 错误，**不声称任意字节
兼容**。动态删除、一般字面标点赋值、持久/自定义提供器 RHS 组合、非 ASCII
名字与完整原版调试渲染不属于本次范围。

## 实际对照

`evidence/pairs.json` 的 **16/16** 本地公开 API 配对符合明确已知答案，检查
加载、请求阶段正常继续和保留的规则 logdata。覆盖等号、标点、字面宏字节
（单次展开）、首尾连字符、空格、作为数据的逗号/单引号、相对更新、相邻宏、
宏结束百分号、字面/计数/RHS 读回、缺失/空目标和额外等号拒绝。
`reproduce.py` 实际执行 12 项判定已知答案/故障控制；`evidence/faults.json`
另保留两端真实缺失文件失败、Rust 强类型宏失败后不再执行下一阶段的证据。
这些是有限观测，**不是全通道等价结论**。

既有隔离运行器也使用未修改完整输入/预期重跑相同的 16 个已筛选原例，向两端
提供相同 UTC 数据并禁止套接字。`collection-tx-with-macro.json#2` 现两端均
完成**全部五阶段**；HTTP/错误/审计/解析断言均通过，但 Rust 原始**调试断言
仍失败**，未豁免、未计通过。原来 Rust 在 State::InvalidName 处停止，后续
检查挂起。`evidence/original-before.json` 保存 T2884 原反例，
`evidence/original-after.json` 保存本次结果。这里保留原 JSON 快照和规则；
完整原始字节、清单、源码快照及双方原始结果位于制品
`a82c8fa0-a73b-43b1-8889-3b0e799aa965`，SHA-256：
`41f29adad582de01a89c104694fd71e5be9c2dea24cbd3943142e69de8cf6966`。
总运行器按预期退出 1：本基线有 12 个 Rust 原例完成但调试断言失败，四个无关
State 错误仍存在（尚未包含 T2884 RESOURCE 修复）。不声称修复这些问题或
完整宿主通道兼容。小客户端的 original-exact 使用原规则和相关合成头；隔离
运行器则使用**完整原事务**。

## 分项检查

Cargo 均继承环境设置并启用 `CARGO_NET_OFFLINE=true`；锁文件不变。
`evidence/environment.txt` 保存允许的版本/链接元数据。

- `cargo test -p modsec --lib --locked`：**340 通过**。
  `cargo test -p modsec --test ordinary_macro_setvars --locked`：**126 通过**，
  包含四个新集成测试。日志见 `evidence/`。
- `cargo build -p modsec --lib --locked`：无预热/共享 sccache 的干净容器
  `3fe7ae92-a69b-4767-901f-4700ceb8e33e` **通过**。基线只复制已修改的
  state.rs 和 action_list.rs；文件 SHA-256 分别为
  `cc95a59641057d0d205c1dc5783cb9f7dfe2929793a650220ecab090ba853d48`、
  `0070542d1aa40ab138e05b98b248d06c9bc0098b5d3da911b9a3ee6188b024dd`。
  初始离线索引缺失，仅复制本地缓存的已锁定公开 crate 索引/归档/源码后通过，
  未联网、未改变依赖。日志 `evidence/clean-build.log`。
- `cargo test --workspace --locked`：**2640 通过，15 个既有忽略**，包含
  `phase1::section_2_1_get_post_get_ruleset_is_transaction_local`。
  作业 `job-0000000000005013`，检查点如上，日志制品
  `fcfa670c-f837-4ada-95ad-8808980023c3`。
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：**通过**，
  同一作业，制品 `3460f01a-67fc-446c-bea4-e7810eb95917`。
  客户端顺序错误修复后另重建并执行
  `cargo clippy -p modsec --example tx_destination_replay --locked -- -D warnings`：**通过**。
- `cargo +nightly fmt --all -- --check`：同一作业**通过**，客户端修改后已重跑；
  nightly 版本见环境文件。
- 本次未统计覆盖率，不声称满足最终验收覆盖率。

初始本地测试用了不存在的头修改方法和错误导入路径，已改为公开借用头 API
和 state 模块。读回测试另揭示宏选择器内等号被错误拒绝，原版实测接受并可
读回，故修正生成宏 token 并重跑受影响测试。最初小客户端在数组中提前执行
两阶段，现改为顺序调用，并用真实错误验证头阶段失败后不执行请求体阶段。

§6.2：没有任何层级依赖新增/升级。§6.4 作者范围判断：没有新增、修改或
契约/不变量受影响的项目 unsafe 对象。新增路径仅含安全 PEG/字符串/字节映射
操作。既有正则选择可能读取新增名字字节，但字节 haystack、所有权、并发和
FFI 不变量不变（原先已支持任意字节 haystack）。未修改 FFI/unsafe/Send/Sync
契约。独立 Safety 仍须核对直接/间接范围，本文不能代替逐对象独立结论。

## 复现

使用本地隔离数据，执行英文版 README 中的完整命令：离线构建
`tx_destination_replay` 示例，用 pkg-config 链接原版 v3.0.17 编译 probe.cpp，
运行 reproduce.py；再离线构建 `modsec-reference-regression-replay`，运行
既有 paired.py 的 `--benign-incomplete`，输出至 `/tmp/T2897-originals`。
后者退出 1，须查看原断言，不得误作兼容通过。输入、命令和原始结果均已保存。
原版通过未经插桩的公开 API 调用，不改输入/预期；不使用流量、钩子、真实会话
数据、凭证或外部目标。

## 当前主线组合更新（2026-12-18）

合并 `ca92cae644423d57b47e4904b8ab5b3b66f24908` 纳入公开主线
`c796b2d5439975be9dea8c5e321856ba6953ab2b`（#1410），无冲突；保留
TX 生产修复、两条 Gap 历史及各自证据。主线在 evaluate.rs 增加规则结果诊断，
无需改动 TX 赋值、Cargo.lock、依赖或 unsafe 契约。新增
`host_debug::expanded_tx_destination_readback_emits_real_rule_results_without_changing_state`
测试组合标点名字赋值、右侧读回、后续真假规则结果及事务关联的宿主观察。
离线锁定的 message_logging 目标实际运行并通过该 1 项；首次误用
phase_diagnostics 目标未运行测试，随后已更正。更广检查单独保存在 PR/任务
证据。原版成对输入/结果及干净构建仍为有界历史证据，并非新的全通道一致性
结论。诊断 Gap 保持开放，待独立范围核对；§2.2 仍未满足。

### 条件规则阶段默认动作组合（#1411）

合并 `1653775111e531afd3e385f6ba2ff27a8cf0b2eb` 纳入公开主线
`5cf41ea36c70c20f1af4de2e80ce788845ff7aed`。条件规则默认动作顺序修改位于
`compile.rs`；TX 目标实现、两份 Gap 历史、依赖与 unsafe 契约均保持不变。
共享测试目标中的新增回归
`default_action_setvar::conditional_defaults_preserve_expanded_tx_punctuation_before_disruption`
覆盖前置/后置默认声明、deny/redirect/pass、干预前标点目标赋值与 RHS 复制、
第二阶段选择器回读，以及 POST/GET/POST 隔离。锁定依赖离线定向执行通过（1 例）。
首次命令误用不存在的 `--test default_actions`，未运行测试；正确目标为
`default_action_groups`。集成 workspace、Clippy 与格式检查结果另记于 PR/任务证据。
此前原版配对与干净构建证据保留原版本归属，仅复用于未变化范围。
不关闭 Gap，不声称满足 §2.2。
