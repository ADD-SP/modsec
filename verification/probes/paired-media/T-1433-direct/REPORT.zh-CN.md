# 跳过阶段 4 时 RESPONSE_BODY 直接可见性

本证据在本地对照已安装的公开 C++ API（`v3.0.17`）与修改前集成 Rust 引擎 `5eaba50330be70688375627a4a607a9dd633f19a`。复用 T-1398 的物理输入行和同一份 `shared.conf`；`native.cpp` 与 T-1398 使用相同公开 API 客户端。合成内容仅为空、pear、peach、banana。没有外部流量或插桩。

精确命令：在本目录执行 `./reproduce.sh`。脚本以 C++17、警告视为错误并通过 `pkg-config modsecurity` 构建，然后运行原生 `defer-p4`、Rust `submit-skip-p4` 和 `attach-skip-p4`。保留完整标准输出和错误。两端运行响应头、提交/追加及阶段 5，故意跳过阶段 4。配置测试直接精确 pear、空正则和受控否定选择器；T-1398 原配置另含计数选择器。Rust 解析器不接受该计数目标，因此共享最小配置省略它；用空值正向匹配与无输入时不匹配来区分“存在但为空”和“缺失”。

原生结果：选中空值触发 `EMPTY` 与 `NOT_PEAR`；pear 触发 `PEAR`；peach 触发 `NOT_PEAR`；超限 Reject 后无保留字节；被拒正文上的直接匹配与原生实测不一致，留作明确的未解决范围。Rust `submit_response_body` 使用已选择且受限的快照，直接选择器/消息结果相同，同时保留原始宿主字节和 API 结果。Rust `attach_response_body` 与原生 `appendResponseBody` 并不等价：跳过阶段 4 时无保留正文，只有阶段 5 标记执行。原生未选媒体也没有直接正文匹配。没有修改阶段 4；宏插值空值/不可用仍由既有回归覆盖。因此改动仅在阶段 4 从未进入时暴露已计算的选中提交快照；不会激活阶段 4 或扩大 MIME 可见范围。

范围与遗漏：覆盖选中空值、选中非空、超限选中正文、未选 MIME，以及跳过阶段 4 的 Rust attach/submit 区别。不对任意媒体规范化、关闭正文访问、流式处理、其他限额/动作或整体兼容性作结论。T-1398 证据未改动。永久 Rust 回归为 `crates/modsec/tests/response_body_submission.rs` 中的 `phase_five_direct_body_selectors_use_submitted_view_when_phase_four_is_skipped`。
