# 无键完整头部变量采用原生多重映射迭代顺序

- **类别/状态：** 可观察语义差异 / 已实现局部修正；等待独立确认。
- **范围：** 在提供的 v3.0.17 Linux/GCC/libstdc++ 构建上，无键完整 `REQUEST_HEADERS` 和 `RESPONSE_HEADERS` 候选值投影。不声明适用于其他标准库、平台、编译器版本、任意字节头名称或其他字典。
- **观测原因：** 提供的源码将 `AnchoredSetVariable` 定义为 `std::unordered_multimap<std::string, VariableValue*, MyHash, MyEqual>`，预留 10 个元素，使用 `emplace` 插入；解析完整集合时遍历映射，并将每个值插入结果向量头部。哈希是 `tolower` 字节之和；相等判断不区分大小写。按键 `equal_range` 属于不同路径。
- **修正：** 完整头部变量使用隔离的 C++17 标准库多重映射索引，复现提供源码的哈希/相等比较、容量预留、插入顺序及反向遍历，从而生成索引排列。Rust 将排列映射回原始借用名称和值字节。不会重排或改写宿主拥有的切片。此方案使用范围狭窄的 Rust FFI 和项目自写 `unsafe`；合并前必须具备 §6.4 Safety 证据及第二位独立审查者。本实现不链接或调用生产 libmodsecurity。
- **永久回归：** `crates/modsec/src/variables.rs` 单元测试覆盖交错重复项及一个原生分组顺序不同于首次出现顺序的较长列表。仍须运行现有 keyed selector、名称变量及 chain 回归。
- **原生证据：** `REPORT-participating-designer.md` 及本目录中的公开复现源码、配置、夹具和原始结果。环境为任务提供的未修改 ModSecurity v3.0.17 与 C++17 工具链。精确源码输入及 SHA-256 清单均保存在此目录。需匹配记录中的绝对 `/opt` 路径及 `/usr/local` 库环境后运行 `sh reproduce.sh`。
- **观测示例：** 输入 `X-Basket=Apple, X-Peach=Peach, X-Basket=Pear` 按 Basket:Apple、Basket:Pear、Peach:Peach 投影。较长输入的物理组序列 Apple、Peach、Req、Basket、Peach、Apple、Req、Basket 投影为 Apple、Peach、Basket、Req，等价键组内保留物理顺序。这些仅是记录构建上的观测，不是可移植保证。
- **局限：** 原生预测来自参与设计者，并非独立验证。Rust 修正前/后配对测量及独立验证待完成。不声明适用于其他标准库、任意输入规模、非 ASCII 名称、按键行为、`*_NAMES` 或 chain 行为；仅要求保留现有相关回归。无安全或性能结论。
