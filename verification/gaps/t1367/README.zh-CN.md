# T-1367 请求处理器状态回读

范围仅限普通保留 `logdata` 中的 `%{REQBODY_PROCESSOR}` 与 `%{REQBODY_PROCESSOR_ERROR}`。不涉及其他请求体错误消息变量或 ARGS。

原始 `verification/gaps/t1318/minimal-rust.conf` 按原样保留（SHA-256：`369c903b960cd3b40a613f42a6e5dc81ce5f3fe6ccea67f267396577b7f2d274`）。该文件的原生运行记录为 `original-native.{stdout,stderr}`；Rust 精确文件运行记录为 `original-rust.{stdout,stderr}`。Rust 因不支持 `INBOUND_DATA_ERROR` 宏而无法加载原始夹具，因此没有成对的 Rust 事务/logdata 观测。这些原文件运行仅用于溯源和说明限制，并非成对 logdata 对照。

成对运行使用单独命名的扩展夹具 `verification/gaps/t1318/processor-readback.conf`，SHA-256：`869cd8e8fdb4f01139048c1991807da7e7ad90630fe1d1ad798b1ee7193db101`。它保留六个原始合成用例（15/16/17 字节 JSON fig/pear/peach、新事务等长/较短对照及 text/plain 对照）、POST `/fruit?q=plum`、先 Content-Type 后精确 Content-Length，并观测阶段 1、2、5。实际 Rust `RuleMessage.logdata` 及对应原生 `data` 记录于 `verification/gaps/t1318/processor-readback-{rust,native}.{stdout,stderr}`。SHA-256：

```
a14683bc2085c52c827028791cf9a9e03c342d27ee52d7d5ce5d66d6ea938952  verification/gaps/t1318/processor-readback-rust.stdout
5cd90df2db30dba4cb0291cdd039d5f9deb77992a11edb263285066938925413  verification/gaps/t1318/processor-readback-rust.stderr
4a62fbc691d0e8b43e4d42a4d009df633f92f61fcbe9acac73b092481576ca2d  verification/gaps/t1318/processor-readback-native.stdout
40e01d1a6b0130d270e8751ca2bb591b13a365186ec55a1df88e88ccdf55097d  verification/gaps/t1318/processor-readback-native.stderr
```

从仓库根目录复现（原生源码为未修改的本地 v3.0.17 公共 C++17 客户端；库 SHA-256：`e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`）：

```sh
cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/processor-readback.conf > /tmp/t1367-rust.stdout 2>/tmp/t1367-rust.stderr
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/t1318/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1367-native
/tmp/t1367-native verification/gaps/t1318/processor-readback.conf verification/gaps/t1318 > /tmp/t1367-native.stdout 2>/tmp/t1367-native.stderr
```

双方原始输出均直接观测到：处理前阶段 1 的 JSON 处理器名和空处理器错误；成功处理 JSON（含等长/新事务对照）后为字面 `0`；JSON 超限时保留 `JSON`、处理器错误为空（区别于独立请求体错误值 `1`）；text/plain 的处理器名为空且处理器错误为 `0`。阶段 5 显示后续状态，包括超限时空处理器错误。这是直接的保留 logdata/data 观测，不是由计数或状态码推断。本有限成对观测不证明完整夹具兼容，也不涵盖其他变量、处理器或默认上限。既有请求体限制与真实失败路径保持不变；未使用外部流量或语料库。
