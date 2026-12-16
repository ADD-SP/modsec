# T-1579 原版五种操作符的计数实测

本材料是参与设计者提供的原版测量，不是独立复验。未修改仓库、原版源码或动态库，未引入生产依赖；不声称 Rust 已通过任何构建、测试、Clippy 或格式检查。仅使用离线合成果物标签和十进制操作数，无网络、插桩、干预或漏洞测试。

## 复现与原始输入
将目录复制至可丢弃的临时目录，在副本执行 `sh run.sh`，不要覆盖原始证据。环境为 /usr/local ModSecurity v3.0.17、g++、pkg-config 和 Python3。主输入为 transactions.tsv；args-get.conf 在查询第一阶段运行，args-post.conf 在表单第二阶段运行，response.conf 在响应标签第三阶段运行。decimal-get/post/response.conf 通过公开 MATCHED_VAR 日志数据另行观测十进制文本。minimal.conf 为五条规则的最小复现，也使用相同 GET 输入。环境、命令、各步状态、源码哈希和构建组件见英文版所列文件；不保留二进制。

## 实际结果与根因范围
主配置分别加载888、888、296条规则，共2072条；每配置复用规则集但每行新建事务，共24次模式/事务运行、16576次规则求值。coverage.tsv 的70个模式/家族/操作符组均含命中及不命中。覆盖全部、字面 fruit/empty/absent 键，计数0/1/2/10、重复标签、空值、其他键、空查询及填充后的新事务。错误来源的参数集合保持零。仅限此前已支持的八个参数/名称/响应集合和既有阶段，不扩大到其他集合。

native-expected.tsv 保存实际有序命中ID；rules.tsv 对应原始物理规则。check.py 对比命中与缺失ID、pear/plum消息、公开集合内容及重复数量、原版默认日志顺序与独立事务标识。原始 stdout/stderr 均保留，不改写随机标识，只对集合读回的键值排序，不调整消息顺序。

实测 beginsWith 为前缀，endsWith 为后缀，strmatch 为字面子串，within 判断候选十进制文本是否位于操作数中。特别是 containsWord 1 和 containsWord 0 都命中计数10；原版把数字当作可接受边界，不能假设通常的字母数字单词语义。对本材料的纯十进制候选，containsWord 等同子串。测量之后阅读原版源码，与实际结果一致；无源码修改或插桩。

最小复现五条 &ARGS 规则均使用操作数1：计数1全部命中；计数10仅 beginsWith/containsWord/strmatch 命中，endsWith/within 不命中；计数0及2均不命中。minimal.txt 保留实际十进制日志文本；decimal 配置进一步观测全部选择器家族的0/1/2/10文本。Rust 根因由作者确认既有家族/操作符准入限制，本材料不代替相同输入的 Rust 修改前后对照。作者应保留#817、数值、TX、请求、转换、错误、正则排除回归，并完善双语§5.5记录。

## 局限与依赖检查
不声称普遍兼容，不涵盖未测阶段、混合查询和表单、操作数宏/转换、正则、非字面键、新原语或其他集合。每操作符额外测量操作数1的否定形式。MATCHED_VAR仅用于公开日志观测，不扩大操作数支持。依赖方面仅本地核对发布归档哈希、481个源码/头文件、Apache-2.0许可证及CHANGES中的已公开通告标识；未查询远端当前通告状态，也未复现通告内容。无Rust依赖变化，不要求或执行cargo audit/deny。完整精确命令和限定范围同英文版。

## Rust 作者前后回放

变更前后均使用完全相同的物理配置和 `transactions.tsv` 回放 Rust。`rust-before.txt` 保留变更前预期的加载拒绝，`rust-after.txt` 保留两个回放测试通过结果。夹具断言有序公开消息 ID、`msg=pear`、`data=plum`，以及最小区分用例中的十进制日志文本1/10。这是参与实现者证据，不是独立复验。永久可执行回归命令为 `cargo test -p modsec --test request_count --locked t1579_native_`。

提交 head `fe25ddb022f0fd1d285e0cdcad704b0396e1f6ad` 上，作者先执行 `cargo clean`，再运行干净锁定工作区构建 `RUSTFLAGS='-D warnings' cargo build --workspace --locked`（通过）。`cargo test --workspace --locked` 通过，包含 crate 的263个单元测试、集成测试及§2.1事务回归。定向测试、Clippy 和格式检查分别记录于双语差距报告。这些均为作者自测，不是独立复验。
