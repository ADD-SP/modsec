# 保留日志元数据中的 RESPONSE_BODY 宏

## 发现与范围

在任务基线 `0ff2c3f902025d217b8590e7a9e4e11b67fc43a7` 上，第 5 阶段 `msg`/`logdata` 插值会把不可用的响应体视图当作 `InvalidMacro("RESPONSE_BODY")`。原始 T-1319 和 #739 记录/原始输出作为来源证据保持不变。v3.0.17 配对原生测量现已确认预期行为：第 5 阶段规则元数据根据保留响应体展开 `%{RESPONSE_BODY}`；保留体为空时展开为空文本，日志阶段不应失败。Rust 现已保持一致。

修复仅限普通 message/logdata 宏展开，不改变选择器/目标解析、提交状态、宿主字节、阶段/响应体策略或其他宏。直接选择器控制揭示一个独立边界：原生将未选中的响应体视为第 5 阶段的“存在但为空”；如果第 4 阶段跳过未选中的已提交响应体，Rust 第 5 阶段的直接 `RESPONSE_BODY` 目标仍不可用。测试记录了这一区别；本任务不改变规则目标可见性或阶段策略。

对 ProcessPartial 和已保留响应体，消息和 logdata 展开保留前缀，而非完整宿主输入。`Transaction::response_body()` 仍是完整借用的宿主输入。新增 `submit_response_body` 与旧 attachment API 均有测试。

## 配对证据与命令

参与设计者基于归档生成的原生证据保存在 `verification/probes/paired-media/T-1398-native/`；使用未修改、已安装的公开 ModSecurity v3.0.17、C++17，无插桩、网络或外部效果。完整命令、环境、来源、限制、原始观测和校验和见 `REPORT.md` 与 `REPORT.zh-CN.md`。原生源码为 `native.cpp`；`reproduce.sh` 可重新构建。源码压缩包 SHA-256：`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。

Rust 回放使用的完全相同宏配置和 13 行夹具为 `T-1398-native/minimal.conf`（SHA-256 `171a0ece58332dc53372855b88e3e5825dc67d4786faa3dc8668fe639f6b15ac`）与 `T-1398-native/inputs.tsv`（SHA-256 `50aeb1ec07475ad49a7f60bbfd437e4b8644ed99b95800778e98f53e34f28c2a`）。配置含 Access On、选中 `text/plain`、上限 5、Reject，以及唯一 P5 动作 `msg:'P5<%{RESPONSE_BODY}>'`、`logdata:'D5<%{RESPONSE_BODY}>'`。输入包含选中/未选中空体、上限内/等于/超限、后续新事务、未选后再选、无 append 控制。每个客户端执行新建 GET `/fruit`、HTTP/1.1、响应状态 200 事务，包含一个 Content-Type、Content-Length 和可选的完整响应体。原生增强配置另测 P3/P4/P5 分隔元数据、干预和直接选择器，完整观测保存在原生报告/原始文件中。

Rust 回放命令（stable Rust 1.100.1）：

```sh
RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example response_body_macro_replay -- verification/probes/paired-media/T-1398-native/minimal.conf verification/probes/paired-media/T-1398-native/inputs.tsv submit >verification/probes/paired-media/T-1398-native/rust-submit.stdout 2>verification/probes/paired-media/T-1398-native/rust-submit.stderr
RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example response_body_macro_replay -- verification/probes/paired-media/T-1398-native/minimal.conf verification/probes/paired-media/T-1398-native/inputs.tsv attach >verification/probes/paired-media/T-1398-native/rust-attach.stdout 2>verification/probes/paired-media/T-1398-native/rust-attach.stderr
```

Rust submit stdout SHA-256 `1cb3a0f97bc8574181dc574f6b11336dbc03b3a1daa12eefb0414da73096e53c`；旧 attachment stdout SHA-256 `fbb1098b59e55ef0c745042644d722ad8c0e64f379ba8f29dc4a94c4b2382ca7`。原生证据 artifact ID `bfe9b2c0-6a81-4a87-87d6-8966e1e7e82b`，归档 SHA-256 `3f4646ce03c7cb85c89c6502f9cea92d192987266e42991eb4d5ba89577c82c3`；为参与设计者测量，非独立验证。

## 结果与限制

原生及 Rust submit 回放中，未选中和保留空体在 P5 消息/logdata 中展开为空；上限内/等于上限展开 `pear`/`peach`；选中 ProcessPartial `banana` 展开保留的 `banan`。选中 Reject `banana` 保留空值并展开为空；宿主输入仍完整为 `banana`。新建选中 `pear` 事务正确恢复独立内容。Rust 旧 attachment 回放得到相同宏值，同时保留原始宿主字节。原生无 append 控制及 Rust 未附加体事务均在 P5 展开为空。既有准确 Reject/ProcessPartial 配置保留 P3/P4/P5 标记和即时干预区别；原生报告更正 T-1319 历史记录中的 ProcessPartial 超限 append 返回值：应为 0，而非 1；保留前缀及干预结论不变。

原生直接选择器控制显示未选中/空视图在 P5 是存在但为空（`&RESPONSE_BODY @eq 1`、`RESPONSE_BODY @rx ^$`）；未选媒体跳过 P4。Rust 独立的聚焦测试分别验证未选提交体及选中显式空体的宏展开为空，并记录 Rust 对未选体的直接 P5 目标不匹配。此处刻意不修改该行为。

覆盖范围限于无害 ASCII 标签、小型物理配置、上限 5、完整响应体提交/附加、已测阶段和普通媒体类型。不涉及流式处理、广泛 MIME 规范化、请求侧行为、语料库、流量或安全测试。原生结论由参与设计者测量；Rust 输出为作者自测。只对实测范围作结论。
