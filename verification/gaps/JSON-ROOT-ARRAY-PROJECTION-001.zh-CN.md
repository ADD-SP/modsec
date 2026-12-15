# JSON-ROOT-ARRAY-PROJECTION-001 — 根 JSON 数组投影

- **类别/状态：** 实现增量；保留范围有限的原生观察与复现。不声称整体 JSON 兼容。
- **范围：** 仅合成水果标签；第一阶段显式选择 `requestBodyProcessor=JSON`，普通根数组及嵌套数组/对象路径。不自动选择处理器。

## 复现

通过公开 Rust API 在第一阶段选择 JSON，再 POST 合成正文
`[{"label":"apple"},["pear"],"plum",{"label":"lime"}]`。第二阶段处理后参数顺序为：

```text
json.array_0.label=apple
json.array_1.array_0=pear
json.array_2=plum
json.array_3.label=lime
```

首个标签还由第二阶段 `ARGS:json.array_0.label` 规则检查，并以 403 拒绝。
使用 `cargo test -p modsec --test request_fields root_json_array_labels --locked`
复现；底层投影与尾随数据错误由
`cargo test -p modsec --lib json_root_array --locked` 覆盖。

事件解析投影仅为无名数组元素分配索引，对象成员保留键，数字文本保持不变，
值保留现有字节参数表示。相邻回归继续覆盖对象根数组、空值/null 区别、配置深度、
结构错误和显式 JSON 选择。嵌套对象/数组路径及兄弟元素延续的原生 v3.0.17 观察
为此索引/路径约定提供依据；本文不声称覆盖所有根数组值、重复键或错误文本。
