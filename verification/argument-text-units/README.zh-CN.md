# 有序独立 ARGS_GET 文本单元

此增量仅扩展 `Engine::load_method_sources`：使用现有解析器、目标变量处理和转换实现（`t:trim,t:lowercase`），按单元顺序编译普通命名目标 `ARGS_GET:fruit` 文本相等规则。它不是合并流包装器。`ConfigSource` 标签保留为诊断来源，允许重复标签。失败候选返回带来源标签的 `SourceError`；不可变 Rust 候选不会修改此前规则集。相较之下，原生 `RulesSet::load(text, ref)` 每次调用都会修改同一规则集：后续调用失败时，先前成功加载的规则仍保留。本 API 不合并共享配置、不更新动作、不修改现存规则集。

## 复现

在提供的本地环境从仓库根目录运行：

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 verification/argument-text-units/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native-argument-text-units
/tmp/native-argument-text-units verification/argument-text-units
cargo test -p modsec --test method_units --locked
```

原生客户端对三个独立夹具文件依次调用未修改 v3.0.17 公共 API `RulesSet::load`，分别传入源标签（绝不拼接）。Rust 集成测试以独立标记的 `ConfigSource` 编译完全相同文件字节，验证命中、未命中及首个匹配规则顺序。仅使用新建的合成本地 URI；不访问网络目标或服务器。

## 观察与限制

环境：`pkg-config --modversion modsecurity` 为 `3.0.17`；C++17 客户端通过 pkg-config 链接；Rust 版本和依赖来自当前检出及 `Cargo.lock`。原生原始输出：`loads=0,1,1`；`?fruit=%20PEAR%20` 产生一条 ID 996050（`pear-hit`）日志规则消息；`?fruit=plum` 产生零条。原生输出其正常、无害的服务器日志诊断。Rust 原始测试观察：去空格且混合大小写的 pear 命中并产生 `pear-hit`；plum 不产生消息；两个同值有序规则中首条拒绝，ID 996042/status 423。其他回归覆盖来源顺序、重复标签、重复 ID、单元边界及后续无效单元。

这是少量命中/未命中/顺序样例，不代表完整语法或完整 v3.0.17 兼容性。此新探针未断言原生后续加载失败时的变更行为。既有 Rust 测试单独证明候选加载出错后此前不可变规则集/事务仍可用。不涉及共享配置或动作更新语义。

## 有界阶段 1 默认转换

同一有序 API 最多接受一个候选级阶段 1 `SecDefaultAction`，限定为 `pass,log` 及已有 `lowercase`/`trim` 转换。该默认值可位于普通阶段 1 `REQUEST_METHOD` 或命名 `ARGS_GET` 规则之前或之后，并通过现有编译器应用于匹配规则。不是每个源一个默认值。不支持的动作/转换及第二个默认值均返回带来源标签的类型化错误；此不可变候选限制不表示原生多次独立加载会拒绝重复默认值，也不支持任意可变策略加载。永久回归覆盖规则前后顺序、命中/未命中/新事务、转换及拒绝路径。参与者提供的原生源文件、夹具、命令、原始输出及限制保存在 `native-ordered-evidence/`，详见其中双语 README 和 §5.5 记录 `gaps/default-action-crs.md`。仅使用本地合成水果用例。

已检入的 `native-ordered-evidence/` 保留原生源文件、精确夹具字节、运行脚本及原始 stdout/stderr/status。其 README 记录独立的 `RulesSet::load` 调用、公开读回、有序规则/消息以及新事务命中/未命中/命中观察和范围限制。同一物理源文件中的同阶段重复默认项在原生端拒绝；同一源文件分两次加载则接受两次。Rust 不可变候选在第二个候选级默认项处返回类型化错误。这是有意的 Rust 合约边界，并非声称与原生重复行为相同。
