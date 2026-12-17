# 作者配对 AFTER 证据（非独立）

实际版本 86741c1813c572cf34d35ecbe47a3fd19ffbc234，临时全新源码与 target。
五份配置各十二个事务，两端均加载。原版规范化观测与 BEFORE 完全相同。
bare 消息相同 8/12，阶段成功配对 11/12；prefix、mixed、literal、TX 均 12/12。
BEFORE 的 InvalidMacro 已消失，但 bare empty-write 在 Rust 绑定空键后返回
InvalidSetVar，body 返回 PreviousExecutionFailed；原版成功存储 plum。
后续 absent-read、empty-read、empty-last 的消息也不同，不能声称完全兼容。
首次全相同断言失败，比较脚本随后完整枚举差异；正常退出只表示生成报告。
完整差异见 comparison-after.json，兼容断言 FAILED。复现命令见 AFTER.md。
源码构建成功并完成六十个事务；未宣称测试、Clippy、格式、安全或验收通过。
产品未改，无插桩、干预或网络事务。原 README 的接口、条件及不可比字段仍适用。
之前 /tmp 因工作区替换未保留，从原 BEFORE 制品恢复完全相同字节，全部六个输入哈希通过。
两端本轮读取同一物理文件，但不能宣称跨轮 inode 连续。没有重新生成输入。
版本、库和锁文件哈希与 BEFORE 一致，仅收集白名单环境；不含二进制或缓存。

本轮按作者请求在 86741c1813c572cf34d35ecbe47a3fd19ffbc234 重测。
Rust 原始记录与上次 3d434ec 逐字节相同，差异和摘要断言相同。
原版也重新执行且与 BEFORE 相同；上一版记录用 -3d434ec 文件名保存。
本轮再次由哈希验证的组合制品恢复文件，不保证跨轮物理 inode 连续。
