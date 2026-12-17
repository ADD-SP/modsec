# 当前 head 作者复测 — 2026-12-17

本报告仅覆盖此前已筛查的 CRS v4.31.0 未修改正向对照：源码提交 `af4996c059bb1bdfc269f685b5c816d33027f242`，`REQUEST-920-PROTOCOL-ENFORCEMENT/920420.yaml`，序号 0 / 测试 ID 1 / 阶段 0。筛查记录见此前证据包；该用例是无 actions/hooks 的普通惰性 POST 表单。未检查或运行该文件的其他示例。缩减输入保存在相邻的 `../fixed-native-rust/original-selected.yaml`（SHA-256 `be65366cbefa69fe3948c421faf558772bf5902b7f200a1a5c64cbcaad256a2f`）。可信离线启动配置为 `verification/crs_offline/fixed-startup-profile.conf`，2165 字节，SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`。

**Rust 产品版本：** `30365462180eb40c2dcdbe8163ef06d20d2def67`（包含 `14051dcc3602a9f15b8f1654625cd15ad5cc1ac4` 的求值器修复）。**Native：** 未修改的已安装 ModSecurity v3.0.17 公共 API；归档身份及本地构建依据见此前证据。`rustc 1.100.1`；`pkg-config --modversion modsecurity` 返回 `3.0.17`。Rust 与 native 客户端是相邻 `after-main-integration/` 和 `fixed-native-rust/` 中保留的公共 API 客户端。两者使用相同固定加载配置和唯一指定的普通请求。执行顺序为先 Rust、后 native；均为本地内存 API 调用，无网络服务。

从 `/workspace` 执行的命令：

```sh
cargo run --offline --quiet --manifest-path verification/gaps/TX-PATTERN-EMPTY-NEGATION-001/evidence/after-main-integration/Cargo.toml
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/TX-PATTERN-EMPTY-NEGATION-001/evidence/fixed-native-rust/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2426-native-current
/tmp/t2426-native-current
```

## 原始实际结果

Rust：

```text
connection=Ok(Continue)
request_headers=Ok(Continue)
request_body=Ok(Continue)
form=Some([OwnedArgument { name: Borrowed([116, 101, 115, 116]), value: Borrowed([118, 97, 108, 117, 101]) }]) processor=URLENCODED error=false
logging=Ok(Continue)
message id=920180 tx=1 phase=1 text=Some("POST without Content-Length and Transfer-Encoding headers")
expected_no_920420=true
retained_ids=[920180]
```

Native：

```text
version=ModSecurity v3.0.17 (Linux)
load=854
connection=1
uri=1
request_headers=callback id=920180 tx=ordinary-form phase=1 text=POST without Content-Length and Transfer-Encoding headers
1
intervention phase=request_headers present=0 status=0 disruptive=0
append=1
request_body=1
intervention phase=request_body present=0 status=0 disruptive=0
form=test=value
logging=1
message id=920180 phase=1 tx=ordinary-form text=POST without Content-Length and Transfer-Encoding headers
expected_no_920420=1
```

## 解释及边界

在所记录的观测通道中，公共 API 结果一致：双方均完成适用阶段，收集普通表单值 `test=value`，仅关联阶段 1 消息 920180，无干预，并分别满足原始的“不出现 920420”判据。这是有界作者 QA，不是完整 harness 复测、所有日志语义的证明或广泛 CRS 兼容性结论。此前 agent-5756 对精确版本 `a870cd4e0922a1864391c68ba4c1a124303fea0a` 的复测应单独看待：该版本尽管表单字段解析和原始判据相同，仍复现了 body 阶段差异。当前修复针对一般的空 pattern-selected negated regex 机制；本次原始请求现已继续。未修改策略、夹具、配置文件、阈值或上游测试/规则。
