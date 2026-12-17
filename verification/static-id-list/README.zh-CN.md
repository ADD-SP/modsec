# 静态普通十进制标识符列表

范围：仅在离线合成花园标签 pass/log 消息上，核对以 ASCII 空格分隔的
静态 `SecRuleRemoveById` 标识符的功能兼容性。不涉及实际策略、安全场景、
外部流量、官方测试集、插桩或通用库测试。

## 设计与结果

现有 Logos/PEG 语句路径已经保留指令正文。原编译阶段仅按逗号分组，
将整个空格列表当成一个整数。新增小型 PEG 产生式，在各既有逗号分组内
识别由 ASCII 空格分隔的非空借用操作数，继续使用原整数、闭区间验证及
选择逻辑。生产依赖、公开 API、求值及日志投递实现均不变。

原版 `RulesExceptions::load` 按 ASCII 空格切分；本次**不推广到任意空白**。
不声明引号、标识符间制表符、数字前缀细节、逗号与原版的兼容性、特殊
数字形式或通用诊断兼容性。保留并本地测试 Rust 原有逗号支持，不将其
声称为原版兼容。混合数字及区间列表复用同一生成语法及既有区间验证。

在基线 `cd9d479feb2ea2ac08109d537347b224831c03c9`，原版接受 `list.conf`
及单规则最小化的 `minimal.conf`，Rust 报操作数无效。
`evidence/rust-before.raw` 保存原始结果；仅添加证据客户端的提交未改变
引擎行为。最初线索为公开 #1229 评论 7820980792；获授权的 T-2554 检出
固定于 `0beea8a892cf176c7cfca9f2fac9ea5c4361edae`，未使用其中任何文件。

十组双端夹具现在在加载、请求头阶段继续结果、宿主消息投递及保留消息
顺序上一致。每组复用规则集创建 GET/POST/GET 独立事务。覆盖无选择器、
单个标识符、两个标识符与分开指令、区间、混合列表、未匹配数值边界
（0 及 i32::MAX）、前导零和重复、单规则最小例及普通无效单词。
保留原始输出，不规范化时间或事务 ID。比较仅忽略原版版本横幅与诊断
措辞，仍比较拒绝结果；原始诊断完整保留。

四个永久测试归组于 `message_logging::static_id_list`，可单独选择。
还验证原有逗号形式、声明前选择器、行号及类型诊断、空或格式不完整的
普通语法、反向区间及溢出。新编空操作数测试最初误期望特定指令诊断，
已改为原有通用语法诊断，并保留 Syntax 类型和第 2 行断言；未删除任何
既有断言或测试入口。

## 复现

使用开发镜像、原版 3.0.17、稳定版 Cargo、nightly rustfmt、继承标志及
锁定依赖。完整命令与英文版一致：

```sh
python3 verification/static-id-list/run.py
python3 verification/static-id-list/compare.py
cargo test -p modsec --test message_logging --locked static_id_list
cargo test -p modsec --test message_logging --locked diagnostic_chronology
cargo test -p modsec --test phase1 --locked three_independent_transactions
cargo build -p modsec --locked
cargo clippy -p modsec --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

最后三项在最终提交分别记录；另在 clean=true 隔离容器锁定构建。
§2.1 是仅使用 pass/log 输入的明确任务验收例外。不运行 workspace 或
通用库测试。原版编译命令在 `run.py`；仅读取本目录夹具。
`versions.txt` 和 `provenance.txt` 仅保存明确允许的版本及源码核查。

## 安全清单与限制

§6.4 直接及间接受影响对象：**零项**。仅改变安全 PEG 解析及安全编译
选择器枚举，保留整数边界、不可变选择器表示及资源契约。不改变 unsafe
块、函数或 impl、FFI 边界、trait 保证、外部资源生命周期、依赖不变量
及并发执行路径。C++ 客户端仅验证原版公开 API，不进入生产引擎。
这不是安全性证明或广泛语法兼容性声明。作者对照不能替代独立审查及
集成复验；Gap `STATIC-ID-LIST-001` 在这些完成前保持开放。

## 后续有限证据（2026-12-17）

上文待确认/排除文字描述本增量当时的历史证据，不代表所有相关范围的最新处置。
后续固定主线独立记录、永久回归链接、有限关闭记录及仍开放的限制，见
[分层兼容性说明](../../docs/ordinary-delivery-compatibility.zh-CN.md)。
这不扩大原测量范围，也不声称全面兼容。
