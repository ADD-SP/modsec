# T-1367 请求处理器状态回读

范围仅限普通保留 `logdata` 中的 `%{REQBODY_PROCESSOR}` 与 `%{REQBODY_PROCESSOR_ERROR}`；不涉及其他请求体错误消息变量或 ARGS。复现使用既有 T-1318 夹具 `verification/gaps/t1318/minimal-rust.conf`，SHA-256 为 `369c903b960cd3b40a613f42a6e5dc81ce5f3fe6ccea67f267396577b7f2d274`。配置总上限 1024、非文件上限 16；六个普通 POST 用例包括 15/16/17 字节的 JSON fig/pear/peach、全新事务的等长/较短用例及 text/plain 超限对照；URI 为 `/fruit?q=plum`，Content-Type 先于精确 Content-Length，覆盖阶段 1、2、5。输入、规则、客户端及原始输出保留在相邻 T-1318 证据和本目录。

从仓库根目录运行（原版 `native.cpp` 编译为原生客户端；本机安装 ModSecurity v3.0.17）：

```sh
sha256sum verification/gaps/t1318/minimal-rust.conf
cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/minimal-rust.conf > /tmp/t1367-rust.out 2>/tmp/t1367-rust.err
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/t1318/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1367-native
/tmp/t1367-native verification/gaps/t1318/minimal-rust.conf /opt/tasks/T-1318/verification/gaps/t1318 > /tmp/t1367-native.out 2>/tmp/t1367-native.err
```

原生客户端阶段 2 实测：短于/等于上限及全新等长/短请求的处理器为 `JSON`、处理器错误为 `0`。JSON 超限保留处理器 `JSON`、处理器错误为空、独立请求体错误值为 `1`；text/plain 超限的处理器为空、处理器错误为 `0`。Rust 阶段 1 回归直接断言处理器为 `JSON` 且处理器错误未设置（展开为空），阶段 2 断言为 `JSON|0`。Rust 示例输出阶段结果和请求体状态，但不打印 `RuleMessage.logdata`；因此 Rust 侧直接回读证据来自针对性回归，而非该次客户端输出。本次不宣称已对照 Rust `.logdata` 或所有快照字段兼容性。与原生观测逐项比较了空值和字面 `0`，没有从计数或状态码推断。原生宿主 API 调用均返回 1 且无干预；Rust 阶段继续且未拒绝。不据此改变既有策略。

原始命令输出及 SHA-256 清单在本目录。夹具来源、输入正文、原生源码及原始配对观测仍保存在 T-1318 目录。本报告仅限所述证据，不代表完整夹具兼容，也不涵盖其他处理器或默认上限。
