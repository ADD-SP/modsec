# Rust enrollment readback KAT

此验证工具通过 `modsec::Engine` 加载两个内置合成文本：空输入和简短的 fruit 配置。输出按阶段汇总的顶层登记数、链规则组数、缺少 ID 的数量及有效设置。阶段计数独立于源读取回执。结果不包含规则 ID 或规则文本。本工具不读取文件、不接受调用方配置、不加载 profile，也不处理流量。

在仓库根目录运行：

```sh
cargo test -p enrollment-readback --locked
cargo run -p enrollment-readback --locked
```

库接口 `summarize` 接受可信的内存文本，通过公开 API 加载，并返回同一个不可变 `RuleSet` 及汇总结果。将来针对 profile 的调用方应保持独立并明确标记为可信；本 KAT 二进制始终只运行两个固定输入。

## 已知答案预期

fruit KAT 从公开编译后登记元数据报告实际保留成员总数及链长度分布：总计四个成员，一个二成员链，以及两个独立组。空输入对应计数均为零。独立的 native 合成 KAT 覆盖实际长度为 2 和 3 的链、两个独立组及空输入。这些固定合成 KAT 分别测试聚合生产者；它们未集成或运行可选的可信 profile 加载路径，也未比较可信 profile 结果或证明端到端等价。

空输入登记的规则组、链和缺失 ID 均为零；有效参数上限为 1000，分隔符为 `&`，响应体访问关闭。fruit 输入保留一个 phase 1 组、两个 phase 2 组、一个链和零个缺失 ID。其有效设置为引擎 On、参数上限 77、分隔符 `;`、请求体访问 Off、响应体访问 On。

## 固定 CRS 仅加载模式

运行 `cargo run -p enrollment-readback --locked -- fixed-crs-load-only`，先核验唯一固定根 `verification/crs_offline/fixed-startup-profile.conf`（2165 字节，SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`），再调用公开 API `Engine::load_file_with_receipt`。该可信根保留 `/opt/owasp-crs-4.31.0` 的 setup 和 27 个有序 Includes，随后追加五项固定启动设置，响应体访问最后。要求恰有 29 个成功读取收据，且根文件收据字节与预先核验字节相同。不接受调用方指定路径，也不执行阶段。

输出仅包含聚合值：读取收据数、保留组数、已登记 `(phase, 声明的数字 ID)` 桶数、缺失 ID 数、链起始规则数，以及从返回的同一 `RuleSet` 读取的五项有效设置。ID 多重集摘要为排序后的 `phase:id:multiplicity` 行（每行 LF 结尾）UTF-8 拼接字节的 SHA-256；不输出任何单个 ID。源文件不可用、身份/收据不符、加载失败或摘要不可用均为不可用并非零退出，绝不能将失败观察视为相等。本模式仅是加载观察，不证明完整配置行为兼容性。

当前固定 profile 对照使用获准的仅加载客户端重新运行。`actual_same_load.py` 输出中每个生产者的 `raw_aggregates` 保留精确发出的汇总词元：Rust 为 `load=success receipts=29 id_buckets=637 groups=637 groups_by_phase=[0, 182, 294, 43, 105, 13, 0] invalid_phase=0 id_multiset_sha256=037e76feca9702e36f1c9085ebf21ddb539c3317f7432cb24f241bbb01f270f6`；native 为 `profile_loaded=854 marker_placements=217 unique_nonmarkers=637 groups_by_phase=0,182,294,43,105,13,0 invalid_phase=0 ids_sha256=037e76feca9702e36f1c9085ebf21ddb539c3317f7432cb24f241bbb01f270f6`。共同字段还包括 57 链、零缺失 ID 和相同五项有效设置。直方图只统计有效 phase，`invalid_phase` 统计被排除的 phase，因此 `sum(bins)+invalid_phase=groups`。当前 native 源码将有效 phase 2–6 映射至 `effective-1` 桶，摘要键也使用相同映射（`verification/native-enrollment-accounting/probe.cpp`）；Rust 使用 0–6 规则 phase 桶。Native 读取回执仍不可用。

早期版本的历史证据（`0,0,182,294,43,105,13` 及 native 摘要 `85aa0bed…acadf9`）仍保留为旧 native probe 实现的独立观测，不归于本次调用。标准化前的 probe 以 native 生命周期 phase 直接索引八桶直方图及摘要；提交 `eb6b1ef8` 将其改为共同规则 phase 映射。因此旧布局和摘要不是对当前源码/运行的矛盾观测。合成规范化 KAT 独立验证；本加载对照不构成完整 profile 行为兼容性结论。

§5.5 验证故障：摘要/阶段表示不兼容属于验证故障，不是引擎兼容性结论。修复后的重跑范围仅限合成规范化 KAT 与固定 profile 仅加载聚合；不运行事务，也不据此推断行为。


版本化字段 `retained_members_v1`、`extent_histogram_v1` 和 `standalone_groups_v1` 报告同一次返回加载中的实际保留成员范围。严格报告解析要求三者齐全，并核对组数、成员总数及独立组边界。跨生产者比较包含每个字段。这些汇总不披露规则 ID 或内容，也不从固定声明推断。

## 显式启用的 Rust 有序源码读取凭据

`cargo run -p enrollment-readback --locked -- fixed-crs-source-receipts-only`
单独输出规范化的 `rust-fixed-source-receipts-v1` 记录。使用前须独立确认未修改的
可信加载路径可以执行，包括其二级资源访问。命令不接受额外参数或用户选择的路径。
加载前核对原始 2165 字节根配置及 28 个固定 Include 的规范路径和哈希，再使用
`load_fixed_crs` **同一次调用**返回的有序 `SourceRead` 快照。核对数量、请求与实际
路径、直接根祖先及每个实际快照的 SHA-256，随后再次核对输入身份。这些检查要求
调用期间可信本地文件保持不变；不提供原子文件系统快照或上游来源认证。

输出包含 `count=29`、`ordered=0:<sha256>,1:<sha256>,...,28:<sha256>` 和
`ordered_sha256=<sha256>`。索引 0 是根配置，1–28 对应现有固定声明中的 Include。
序列哈希的输入为实际凭据顺序的 ASCII `index:sha256` 记录，每条以 LF 结束。
不输出路径、源码、单条规则 ID、环境设置或存储数据。失败只输出匿名原因并以非零
状态退出，不输出部分凭据。`fixed_receipts::validate_fixed_crs_source_receipts`
核对精确规范格式、完整固定哈希顺序、数量、索引和序列哈希。提供的字符串通过验证
**不等于**证明实际发生了加载。由声明生成的合成记录仅为 KAT，不是实际观测。

此报告不改变原有启动输出、Python schema、launcher、原生客户端或严格比较逻辑。
原生有序读取凭据仍然**不可用**。源码凭据仅涵盖成功读取的配置源码，不涵盖二级
短语/IP 资源读取、全部文件操作、事务、生效规则顺序或执行等价性。不需要原生重跑。
