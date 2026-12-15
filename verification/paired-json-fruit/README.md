# Paired JSON fruit observations / JSON 水果配对观测

This offline synthetic fixture pairs the existing Rust public-API client with a native ModSecurity v3.0.17 client. It is a reproducibility aid, **not an independent comparison**. Both run from this directory; native requires the local `modsecurity` pkg-config package and C++17.

## Run / 运行

From the repository root:

```sh
cargo test -p modsec --test paired_json_fruit --locked -- --nocapture
cd verification/paired-json-fruit
c++ -std=c++17 -Wall -Wextra -Werror native.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/paired-json-fruit
/tmp/paired-json-fruit | tee native.raw
```

Run the Rust test with `--nocapture` to retain its assertion outcome. The test fixture paths are rooted at the Cargo manifest, while the native executable expects its working directory to be this directory. Both clients load the exact `fixtures/rules.conf`, use POST, `Content-Type: application/json`, and process headers before the body. Case order is identical.

## Cases and scope / 用例与范围

The object case puts URI `apple=query` and JSON `apple=red` in the same request, with distinct rule IDs/statuses, to distinguish `ARGS_GET:apple` from the selected JSON argument `ARGS:json.apple`. A second object fixture has a different JSON value and retains the query positive. The root array uses configured `json.array_0` and `json.array_1` labels; the no-label controls use unrelated pear/gold values. A positive means a retained rule message and a deny body-stage outcome; a no-label control expects no phase-2 match and continuation. Different native/Rust observations must remain recorded as observations, not assumed equal. Neither client is modified to hide other matches.

These runs exercise public retained messages and returned stage outcomes only. They make no claim about unobserved internals, general compatibility, or independent verification. No external traffic or official corpus is involved. The complete latest native stdout is checked in as `native.raw`; `paired.raw` also retains the Rust test output and the initial full native transcript. Exact native source and shared physical byte fixtures are checked in alongside them.

上述离线合成夹具将 Rust 公开 API 客户端与原生 ModSecurity v3.0.17 客户端配对，用于复现，**并非独立对照**。两端加载相同规则，使用 POST 和 `Content-Type: application/json`，并按相同顺序先处理请求头再处理请求体。对象用例在同一请求中同时提供 URI `apple=query` 与 JSON `apple=red`，以不同规则 ID/状态区分二者；根数组使用显式 `json.array_0`、`json.array_1` 标签。正向用例保留匹配消息和阶段结果；无标签控制使用不同的 pear/gold 值并期待无阶段二匹配。任何两端差异均如实保留，不推定一致。

请从仓库根目录按上方命令运行 Rust 测试，再进入本目录编译并运行原生客户端。原生程序要求工作目录为本目录，需本地 `modsecurity` pkg-config 包及 C++17。命令、源码、物理夹具和两端原始观察结果随仓库保存；结果仅限上述公开消息和阶段返回值。
