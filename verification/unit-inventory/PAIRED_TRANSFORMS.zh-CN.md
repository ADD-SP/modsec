# 合成转换配对报告

`paired_transforms.py` 与 `test_paired_transforms.py` 将仅用于测试的原生转换
分发器和 Rust unit-replay 转换适配器的实测输出配对。每次报告调用只写入一次
私有源文件，内容为规范化的声明用例列表；每次配对观测前都会重新核对其摘要。每个生产器
分别绑定到该摘要和条目序号，且观测输入必须匹配声明用例。缺失、过期、错位或
源被修改的观测不可用，不会被当作实际输出。每行保留来源标识和序号、来源及输入 SHA-256、两侧独立的期望状态、原始
期望值、实际输出字节（十六进制；空字节串表示为 `""`）以及比较结果。实际输出
不会从期望值推导。字节相等性与每个生产器对夹具预期的断言分别报告，即使预期
本身错误亦然。Rust 传输失败保留 stdout/stderr 的 base64，并记为不可用而非
断言失败。

对于序号 0、1 和 13 的固定普通用例，测试还会完全省略来源中的 `output`
成员（而不是提供 `""`）。两个已编译客户端仍分别实测得到 `apple`、`PeAr`、
`apple`；配对字节相等为真，但 native 期望状态为 `missing`，Rust 为
`not_asserted`。因此缺少预期不等于实测空输出，预期断言与实际结果之间的比较
保持独立。复现命令：`python3 -m unittest -v
verification.unit-inventory.test_paired_transforms.PairedTransformTests.test_missing_expectation_still_measures_lowercase_identity_and_mixed_case`。
范围仅限这些静态合成输入及本地客户端。

从仓库根目录仅运行此专用合成测试：

```sh
cd verification/unit-inventory
python3 -m unittest -v test_paired_transforms
```

原生测试模块仅作为库导入，其 runner 的 `main` 受入口保护。此测试不运行参考实现
CLI、库存脚本或官方夹具。这些固定 KAT 仅验证传输、期望及字节比较记录，不代表
兼容性结论、更广泛的转换覆盖或安全测试。

固定操作集仅为合成水果文本上的 `lowercase`、`none`、`trim`、`trimLeft`、`trimRight` 和 `length`。方向 trim 用例包含双侧填充、单侧空格、空标签和普通标签，结果保留相反一侧的空格，不会从 `trim` 推导。测试分别保留错误预期与不可用的生产器结果，并与实际输出区分。不读取库存夹具，也不推算套件通过数。

从仓库根目录复现：`python3 -m unittest -v verification.unit-inventory.test_paired_transforms verification.unit-replay.test_transformations.TransformationByteKAT.test_directional_trim_dispatch_and_negative_controls`。本环境原生侧 `pkg-config --modversion modsecurity` 为 `3.0.17`，编译参数为 `-I/usr/local/include -lmodsecurity`；原生分发器调用上游 `Transformation::instantiate("t:" + name)` 与 `transform`。Rust 侧通过工作区公开的 `modsec::Transformation::{TrimLeft,TrimRight}` 和 `apply_transformations`。本修订实测双侧填充输入十六进制 `2020706561722020`：左侧输出 `706561722020`，右侧输出 `202070656172`，两侧一致；单侧、空和普通标签亦与对应预期相符。负向控制检查另一边空格保留及未知兄弟操作不可用/不支持。仅为本地合成测量。
`paired_report()` 返回内存报告；`write_report(PATH)` 仅写入显式指定的路径。
默认不写入报告。这仍是有限的生产器 KAT，不代表语料覆盖。

此外，replay 到 report 的组合 KAT 将本地编写的惰性夹具通过
`trusted_source_bytes` 传给 `replay_entry`；此受限选项只对这些内存字节求哈希，
不会打开路径。夹具摘要在 discovery 和 stream 中独立声明；report 另行核对
source、ordinal 与 case 身份。adapter 是内存中的 lowercase feeder，不启动子进程。
正向用例包含经认证的 Rust replay 测量；native 兄弟侧缺失，因此配对比较仍不可用。摘要脱离的负向用例仍如实标记 Rust producer，但逐例观测不可用；未提供或推断 native 测量。这是合成工具 KAT，不代表兼容性
或测试套件结论。
# 来源出现位置绑定

`replay_bound_entry(source_bytes, source_identity, ordinal, declared_case, feeder)` 在调用现有重放路径前，按精确的从零开始位置检查所提供 JSON 字节，并使用保留 JSON 类型的结构相等比较。重复的相同用例仍是不同位置。这仅建立调用方关联；字节和身份由调用方提供，并非真实性认证。旧 `replay_entry` 和仅摘要行为仍可用，但本身不会把声明用例绑定到序号。

## Rust 生产器的来源绑定集成（T-2081）

合成配对路径现在将手工构造的内存 JSON 字节及其精确位置，通过 `replay_bound_entry` 绑定后再调用现有 Rust 单元回放适配器。因此报告使用 Rust 生产器在绑定位置产生的字节观测，而非内存转换模拟或脱离来源的文件快照。这仅证明调用方提供数据的位置关联，不认证来源真实性，也不证明与原生/ModSecurity 完全兼容。现有固定水果输入和适配器限制仍然适用；不支持或不可用的观测不会被提升为通过。
