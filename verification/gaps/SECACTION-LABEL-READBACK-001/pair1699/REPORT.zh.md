# T-1699 缺失 TX 标签事件修复证据

## 范围与发现

这是修复检查点 `ac74f74f78a5bd4de095d31cc8f9892cebbfdd24` 的参与作者证据，不是独立复验或 Gap 关闭。设计成员共享矩阵报告及完整 source-only 证据包见 [`evidence/REPORT.md`](evidence/REPORT.md)。原生测量和 T1637 证据仍由父级 Gap README 链接。跨隔离环境无法取得原始四个较大输入；本文四项明确标为重新构造，不冒称逐字复跑。

六项真实缺失 TX 控制将本问题与已测的 present-empty TX 区分开：`TX:never` 不存在，而不是存在但值为空。原版 v3.0.17 在无普通消息更新和 `msg:'apricot-update'` 更新两种情况下，均省略已声明 SecAction 事件；此前 Rust head 却保留空事件。四个新增较大配置含前序 TX 写入和下游见证，复现公开现象。修复后仅省略额外事件，后续消息和 TX 读值仍保留。

## 复现与结果

未修改本地 v3.0.17 公共 C++ 客户端和 Rust 公共示例，使用完全相同的物理配置和输入，位于 `evidence/six/` 与 `evidence/native-baseline/`。保留原生原始结果和源码，不归档二进制。修复前 Rust 分别使用设计成员实际编译的 `a4147a006766c2c12ec2142171c42f9187059b43` 与 `63cd645f76700a19b2e228406216653e611689d5` 工作树。修复后 Rust 使用独立工作树 SHA `ac74f74f78a5bd4de095d31cc8f9892cebbfdd24`、`CARGO_TARGET_DIR=/tmp/target1699-fixed`、`RUSTFLAGS='-D warnings'`，命令为 `cargo run --locked -p modsec --example pair1699 -- CONFIG INPUT`。精确命令、实际 SHA、源码、六项夹具、规范化输出、全部原始输出/错误输出及状态均保存在 `evidence/`。

在192项接受配置中，修复后首次调用的有序保留消息及原矩阵六项 TX 读值与原版一致132项；36项显式空消息配置两端均拒绝。剩余60项差异仍保留，属于参与矩阵报告中单独说明的 `SecAction RULE:id` 源读值/`data` 行为；本补丁不声称修复。六项缺失 TX 配置现在首次调用消息及共享 TX 读值均与原版一致。四项重构例仍保留 `977202|present|picked=[]`、`977203|empty|`、`977205|seed-control|`；Rust 不再插入 `977201`。六项均加载成功，每个新事务执行两次阶段调用且返回 `Continue`。完整矩阵保留 present-empty、非空水果标签、前后缀、匹配/未匹配 SecRule、普通更新及新事务控制。

实测的重复调用累计差异仍单独开放。`fixed-comparison.tsv` 仅汇总首次调用一致性；每次调用均保存在原始及规范化记录。`RULE:id` 元数据和重复 `process_request_headers` 行为均未由此补丁改变。

## 回归与限制

永久 `action_update` 覆盖现在断言：对已声明 SecAction，缺失或 present-empty TX 宏导致空消息扩展时仅省略事件；包含普通 `msg` 更新的控制、非空前后缀、非空水果标签、动作 TX 写入及下游读值、匹配 SecRule 的空标签和新事务控制仍有效。不会泛化丢弃空消息、跳过动作执行或更改错误准入。

此检查点作者测试分别通过：聚焦回归1/1、`cargo test -p modsec --test action_update --locked`（36/36）、`cargo test -p modsec --test phase1 --locked`（90/90）、`cargo +nightly fmt --all -- --check`。这些与矩阵构建/运行分别记录。未声称干净 workspace 构建、全 workspace 测试、Clippy、覆盖率、官方/CRS、随机规模、性能、独立审查或§6.4 安全验证。未修改 FFI/unsafe。未使用在线流量、网络、插桩、干预、凭证、安全测试或非水果输入。依赖、来源许可和公告检查局限见配对报告；没有依赖变更。

待当前 head 独立审查和必要复验后再决定状态；作者报告本身不关闭 Gap。

## 空 ARGS 边界及既有测试协调

首次 workspace 测试发现既有 Rust 用例期望 `msg:'%{ARGS:fruit}'` 扩展为空时仍保留 SecAction 事件。修改用例前，我用相同公共原生 C++ 客户端、相同物理规则和 GET `/quince` 输入，测量未修改本地 v3.0.17。原生加载成功、请求头返回 `1`，但没有 callback 或保留事件，`TX.fruit` 不存在。加入普通非空前缀（`fruit=%{ARGS:fruit}`）后，原生保留 `977221|fruit=|`。原始观测和命令保存在 `evidence/args-*-control.*`。因此既有 logdata 回归现在给 `msg` 加非空前缀，同时继续断言空 logdata、TX 写值/读回；另有永久回归单独断言空 ARGS SecAction 事件省略且动作副作用及下游读回仍在。首次失败由原生实测解决，没有隐藏失败或扩大到未测行为。
