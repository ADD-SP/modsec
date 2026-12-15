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

本地原生参考为未修改的已安装 ModSecurity v3.0.17（`pkg-config --modversion
modsecurity` 输出 `3.0.17`；编译/链接标志来自 `pkg-config`）。从仓库根目录运行公开 API
探测：

```sh
g++ -std=c++17 $(pkg-config --cflags modsecurity) verification/gaps/JSON-ROOT-ARRAY-PROJECTION-001-probe.cpp -o /tmp/json-array $(pkg-config --libs modsecurity)
/tmp/json-array
```

原始输出保存在 原生客户端源码保存在 `JSON-ROOT-ARRAY-PROJECTION-001-probe.cpp`，原始输出保存在 `JSON-ROOT-ARRAY-PROJECTION-001-native.out`；客户端按上述流程构造四组独立规则和事务。原始输出：

```text
ARGS:json.array_0.label expected=apple load=2 body=1 hit=1 status=403
ARGS:json.array_1.array_0 expected=pear load=2 body=1 hit=1 status=403
ARGS:json.array_2 expected=plum load=2 body=1 hit=1 status=403
ARGS:json.array_3.label expected=lime load=2 body=1 hit=1 status=403
```

每个独立原生事务均在第一阶段显式启用 JSON，在第二阶段处理同一水果合成正文，
并使用对应字面值测试一个候选键控选择器。四项干预均为正向选择器观察，涵盖嵌套数组、
数组标量及继续处理后续对象兄弟项。这是范围有限的原生证据，并非 Rust 与原生的完整
对照矩阵或广泛 JSON 兼容性声明。

事件解析投影仅为无名数组元素分配索引，对象成员保留键，数字文本保持不变，
值保留现有字节参数表示。相邻回归继续覆盖对象根数组、空值/null 区别、配置深度、
结构错误和显式 JSON 选择。嵌套对象/数组路径及兄弟元素延续的原生 v3.0.17 观察
为此索引/路径约定提供依据；本文不声称覆盖所有根数组值、重复键或错误文本。
