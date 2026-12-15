# XML 请求参数投影（规范摘要）

本文是 PR #382 中简单 XML 参数键变更的规范用户文档，取代该 PR 原始正文中“解释未决 / 没有生产修复”的范围描述及此前相互矛盾的阶段性说明。历史观察不会被删除：永久 §5.5 记录 [`XML-ARGS-LEAF-001`](../verification/gaps/XML-ARGS-LEAF-001.md) 保留时间线、已更正及被取代的证据、根因调查和解决结果。

## 行为

对于普通、格式良好的 XML 文本叶节点，Rust 使用完整元素路径并添加 `xml.` 前缀来生成 `ARGS` 键。因此 `<root><fruit>apple</fruit></root>` 的键为 `xml.root.fruit`；根级 `<fruit>apple</fruit>` 的键为 `xml.fruit`。同一路径的重复叶值保留其值和顺序。针对性键查询回归测试验证证据支持的键，并拒绝旧的嵌套键。这是聚焦的兼容性修正，不代表完整 XML 兼容性。

## 证据与实现

永久记录为 §5.5 的 [`XML-ARGS-LEAF-001`](../verification/gaps/XML-ARGS-LEAF-001.md)。生产路径处理及成对测试位于 `crates/modsec/src/xml.rs` 和 `crates/modsec/tests/request_fields.rs`；原生普通公开 API 探测源码/输出位于 `verification/gaps/xml-args-matched-name-log.cpp` / `.out`，以及 `xml-args-leaf-native-matrix.cpp` / `.out`。原生匹配名称观察区分嵌套键 `xml.root.fruit` 与此前假定的 `xml.fruit`；单根情形对应 `xml.fruit`。永久记录明确标注此前矛盾观察为历史或已被取代；修复前 Rust 的预期不构成修正后行为的证据。

运行针对性回归：

```sh
cargo test --locked -p modsec --test request_fields xml_
```

集成 head 所记录的检查还包括 `cargo test --workspace --locked`、启用 warnings-denied 的锁定工作区构建、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo +nightly fmt --all -- --check` 和 `git diff --check`。这些是 PR 记录的检查，不是整体兼容性证明。

## 限制

若计入查询参数后，XML 文本叶节点数量超过 `SecArgumentsLimit`，处理器会保留已接受的叶节点前缀并报告请求体处理错误。第二阶段规则仍可读取该前缀。成对超限观察及证据局限记录于 `verification/gaps/XML-ARGS-LEAF-001.md`。

证据和行为范围仅限简单、格式良好的本地 XML 元素文本及普通内存公开 API 探测。不包括高级 XML、命名空间、格式错误的 XML、DTD/实体、外部资源或插桩，也不对更广泛的 XML 处理器行为作出结论。
