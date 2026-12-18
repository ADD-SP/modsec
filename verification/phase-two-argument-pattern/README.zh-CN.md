# 第二阶段参数值模式上下文（T-2754）

基线为主线 `f54d116d7adcbf54aee3765fcb26077047aaddc9`（#1314），实现前已合入。
修复普通正向、非链、非 multiMatch 的 ARGS、ARGS_GET、ARGS_POST 值模式选择：
由数据源是否可用决定选择，而不是限定请求头阶段或无表单。保留实际字段名、原模式
分组、追加目标后缀、逐候选动作及最后保留的上下文。不改变参数存储、解码或公开 API。
#1326 的名称集合分组属于独立范围；未修改其名称判定或分组辅助函数。

## 复现

```sh
OUT=/tmp/t2754-replay bash verification/phase-two-argument-pattern/reproduce.sh
python3 verification/phase-two-argument-pattern/compare.py /tmp/t2754-replay
cargo test -p modsec --test target_update --locked phase_two_argument_pattern
```

仅使用镜像内原版 v3.0.17 与本地无敏感数据夹具，不发网络流量、不插桩。
查询模式发送 GET URI；表单模式发送 POST /f，将 URI 查询字节作为表单请求体，
Content-Type 为 application/x-www-form-urlencoded，启用请求体访问。
36 个固定配置/模式组合、540 对事务在实测观察范围一致：加载、阶段继续、无干预、
回调顺序、保留日志数据、严重度/标签、捕获 TX 读回以及相邻 count/walk/last 动作。
包含空独立事务、未命中、解码名称、大小写、重复/交错字段、不等值及追加目标命中/缺失。
这不是正式随机验证计数。根因是编译后的 ARGS 模式在表单或后续阶段被禁用，
另一些仅限第一阶段查询的门控丢失实际字段身份、动作分组和最终上下文。

原反例：第二阶段 ARGS:/^birch_/，请求体 birch_a=bronze，可追加 ARGS:basket。
原版记录 ARGS:birch_a~bronze；旧 Rust 不追加时不选择，追加时保留模式字符串。
ARGS_POST 追加及第二阶段 ARGS 查询也有差异。基线已有矩阵 30 个文件中 8 个不一致；
原始输入/结果存于英文报告所列不可变证据。新夹具和原版快照永久纳入同一集成测试模块。
3 个错误路径配置在双方均拒绝。一个合成草稿的未加引号等号被双方拒绝，已单独存证，
不计执行成功；修正合成输入分隔符后重跑，未修改任何官方输入或预期。

比较工具不改写字段名或值，分别比较观察和元数据流；已知答案与篡改名称、值、严重度、
缺失 TX 输出的负控均有效。原版原因/字节引用原始文本保留但未比较，偏移兼容性待验证。

## 检查、依赖与安全范围

生产检查点为 `07557d87bdf6c752067c6bccaba3a4295e40128a`。
目标更新 130、普通宏动作 118、请求体契约 54 项通过；随后新增错误测试后 3 项选中测试通过。
首次局部修改曾导致 5 个已有 GET+TX 追加回归失败，恢复原来源分支后全部既有测试通过。
干净容器、锁定依赖、离线构建通过；使用本地锁定源码 vendor，不改依赖版本或编译标志。
最终工作区回归（含 §2.1）、all-target Clippy 和 nightly fmt 的结果另行记录，完成前不算通过。
工具版本、完整命令、源码归档散列与原始构建日志见英文报告和 provenance.txt。

无直接/间接/开发/构建依赖更新，故未触发 14 天准入；生产引擎不链接 ModSecurity。
无新增或修改项目 unsafe/FFI 代码；新增可达选择可能间接送入现有检测器，保守清单为
`modsec::detector::detect_sqli`、`detect_xss` 两个安全包装、`modsec_detect_sqli`、
`modsec_detect_xss` 两个 unsafe extern 声明，以及 detector_abi.c 对应的两个 C 桥。
无 unsafe impl。第三方 pcre2 仍接收有效字节切片，所有权、生命周期、ABI 和并发契约不变。
已请求 Driver 安排第二审查和专职 Safety；常规测试不替代独立安全证据。

## 待验范围

此切片已实现但 Gap 未关闭，仍需当前完整提交的独立复验。名称选择器、规则链、multiMatch、
否定、查询与表单混合排序、跨集合联合、非参数/TX 追加、JSON/XML/上传、一般非 ASCII、
原因及引用偏移、审计、持久化、完整官方/CRS 测试、正式随机验证和覆盖率统计均标记 HELD，
不是通过或兼容。已有第一阶段 GET+TX 回归继续保护，不据此宣称表单或后续阶段 TX 追加已修复。
无最终验收或阶段切换声明。英文报告是精确技术命令与清单的补充。

## 当前主线集成复测（2026-12-18）

实测实现 SHA：`7c0201cb9eab341e915ab2661767cca2a9059d96`，合入主线
`5074789f3`（含 #1329、#1338、#1341）。元数据冲突保留主线聚合参数
元数据优先，其次为更新的参数模式元数据，再次为旧元数据；主线独立的
名称上下文分支也保留。未修改夹具、预期、依赖、unsafe 契约或 FFI。
后续仅文档证据提交复用这些结果，不声称重新执行。

独立记录各检查（rustc/Cargo 1.100.1，继承 Cargo 设置）：

- `cargo test -p modsec --test target_update --locked`：131 通过。
- `cargo test -p modsec --test ordinary_macro_setvars --test request_body_contracts
  --test chained_rules --locked`：分别 120、55、122 通过；chained_rules
  原有一个忽略测试，不计通过。
- `cargo test --workspace --locked`：退出 0，含 §2.1 回归及文档测试。
  作业 `job-0000000000004827`，原始记录
  `cc1373de-abdf-4e4d-820a-2dd9ca7e08a8`。
- `cargo +nightly fmt --all -- --check`：退出 0，记录
  `03fe33e6-d6e3-4dfc-9896-4f7b4c213ed3`。
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`：退出 0，记录
  `4eb495ef-0f87-46ed-a414-cbdc848281a2`。
- `create_container(clean=true)` 的检出与上述 SHA 一致。首次离线锁定构建
  因干净索引缺少 json-event-parser 在编译前失败，记录
  `7c4e1dae-3f86-4ce8-abb4-25dfdb5cff8a`。使用已有本地缓存执行
  `cargo vendor --locked --offline /tmp/t2754-vendor`，复制归档后执行
  `cargo build -p modsec --locked --offline --config
  'source.crates-io.replace-with="vendored"' --config
  'source.vendored.directory="/tmp/t2754-vendor"'` 成功。无预热、sccache、
  target 覆盖或标志替换。vendor 归档 SHA256：
  `1572fabee287a1bee60788f839b13ff140b8075090d2337e6e3636b89c3f2fc9`；
  构建原始日志 `4709cc3a-83bd-49a5-81cf-a87645fc5a8b`。
- 执行 `WORK=/tmp/t2754-refresh-client OUT=/tmp/t2754-refresh-pairs bash
  verification/phase-two-argument-pattern/reproduce.sh`，然后
  `python3 verification/phase-two-argument-pattern/compare.py
  /tmp/t2754-refresh-pairs`：36 文件、540 对事务一致；三个错误控制均被两端
  拒绝；比较器已知答案及负控制通过。原始双方输出、stderr、构建日志归档：
  `b134830b-55f9-41f6-80af-b780c640ab32`，SHA256：
  `e663c803520cb97177919faf57a265c2d1e23b5cdd7e3996ac0529099a281887`。
  使用已跟踪的输入和客户端，以及未修改的本地 ModSecurity v3.0.17；
  无网络测试流量。

以上仅为实现者结果，不代替独立审查或 Safety 证据。§6.2/§6.4 清单及全部
HELD 范围仍适用。旧独立报告绑定旧 head；合并前请求增量精确 head 审查及
Safety 复核，由独立 Merger 决定。Gap 保持开放。
