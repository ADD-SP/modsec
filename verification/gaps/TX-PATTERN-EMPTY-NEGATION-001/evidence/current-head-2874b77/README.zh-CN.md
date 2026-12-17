# 精确 head 作者复测 — 2026-12-17

本地有限复测仅覆盖此前筛查过的未修改 CRS v4.31.0 正向对照：源码 `af4996c059bb1bdfc269f685b5c816d33027f242`，`REQUEST-920-PROTOCOL-ENFORCEMENT/920420.yaml`，序号 0 / ID 1 / 阶段 0。该用例是无 actions/hooks 的惰性普通 POST 表单；未检查或运行该文件的其他示例。输入：`../fixed-native-rust/original-selected.yaml`，SHA-256 `be65366cbefa69fe3948c421faf558772bf5902b7f200a1a5c64cbcaad256a2f`。可信离线配置：`verification/crs_offline/fixed-startup-profile.conf`，2165 字节，SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`。

Rust 精确版本为任务 head `2874b77c4ce8d1c83b2474176d4e80dad94b9f88`；native 为未修改的已安装 ModSecurity v3.0.17 公共 API。先 Rust、后 native，均为本地公共 API 调用，无网络服务。

从 `/workspace` 执行：

```sh
cargo run --offline --quiet --manifest-path verification/gaps/TX-PATTERN-EMPTY-NEGATION-001/evidence/after-main-integration/Cargo.toml
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/TX-PATTERN-EMPTY-NEGATION-001/evidence/fixed-native-rust/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2426-native-current
/tmp/t2426-native-current
```

## 原始实际结果

Rust：`connection=Ok(Continue)`、`request_headers=Ok(Continue)`、`request_body=Ok(Continue)`；表单 `test=value`，处理器 `URLENCODED`，处理器错误 `false`；日志阶段 `Ok(Continue)`；保留消息 `920180`、事务 `1`、阶段 `1`；独立记录原始判据 `expected_no_920420=true`；保留 ID `[920180]`。

Native：版本 `ModSecurity v3.0.17 (Linux)`，加载数 `854`；连接及 URI 成功；请求头回调将消息 `920180` 关联事务 `ordinary-form`；请求头及请求体阶段均无干预；请求体成功；表单 `test=value`；日志成功；保留消息 `920180`、事务 `ordinary-form`、阶段 `1`；独立记录原始判据 `expected_no_920420=1`。

## 结果与边界

所记录公共 API 观察一致：双方均收集表单字段，成功完成请求体和日志阶段，仅关联阶段 1 的 `920180` 消息，无干预，并分别满足未修改的原始缺席判据。作者 QA 仅限上述通道和一个获准用例；不证明完整 harness 等价或广泛 CRS 兼容。加载聚合 `load=854` 不作为事务证据。规则、夹具、配置、阈值及上游测试均未修改。
