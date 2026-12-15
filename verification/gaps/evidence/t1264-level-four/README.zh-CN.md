# 有界 level-four 诊断：保留的复现材料

本夹具记录 T-1264 合成 GET/POST 水果标记比较。使用本地 ModSecurity v3.0.17，在新建的私有临时目录运行；不发送网络流量。`rules.conf` 使用相对诊断日志路径，输出只留在临时目录。Rust 配对回归为 `crates/modsec/tests/debug_log_level.rs::level_four_pairs_fruit_message_markers_with_the_matching_transaction`，输出也位于操作系统临时目录。

## 原生运行器

将 `rules.conf` 和 `client.cc` 复制到私有临时目录，运行 `c++ -std=c++17 client.cc $(pkg-config --cflags --libs modsecurity) -o client && ./client`。本目录保存隔离环境的一次原始 stdout、stderr 和 native debug log。原生诊断格式不要求与 Rust 事件词汇一致；比较范围仅限无害 pass/log 标签与事务/消息的关联。

Rust 回归还断言每笔事务恰有一个匹配的规则消息关联、无水果标签串扰、阶段边界，以及有界诊断输出不包含水果原文。限制：不声称 native/Rust 日志完全等价，不覆盖完整 ModSecurity 诊断，也不涉及策略/安全效果或超出实现文档所述追加语义的并发顺序保证。
