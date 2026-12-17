# 已启用正文访问的普通文本字段宿主读取

固定主线：`029c38c1a8ea14c5784d2d21f04437e06ff6f96d`。只用全新、内存中、正确编码的合成文本字段，正文访问明确 On，引擎 On，审计 Off，规则仅 pass/log。不涉及流量、文件上传、畸形输入、插桩、官方测试或旧产物。原版 ModSecurity 3.0.17 的 pkg-config 和运行时身份均已核实。发布包 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。工具版本为 rustc 1.100.1、cargo 1.100.1、g++ 14.2.0；继承 Cargo 设置，离线、锁定依赖，无覆盖或依赖变更。

**此范围不存在字段名宿主读取缺失。** 现有 `Transaction::request_body_arguments()` 返回的 `OwnedArgument` 已提供 `name.as_bytes()` 和 `value.as_bytes()`。旧 Rustdoc 误称仅限 URL 编码。宿主切片保持 `mint=green, sage=, mint=fresh` 的顺序、重复字段和空值；正文处理前及无正文新事务中不存在；阶段 2、3、5 均保持可读。索引 1 的原始分段头存在，索引 3 不存在。同一规则集依次执行正文、无正文、正文三个事务，断言全部通过，无需新增 API。

`exact` 的 **48 条有序消息完全一致**，覆盖 MULTIPART_NAME 裸及带键计数、字段名、ARGS_POST_NAMES、ARGS_POST:mint、消息中的裸及带键字段名宏，以及阶段 1/2/3/5。原版公共阶段调用返回 1，Rust 返回 Continue。原版通过公共 `m_rulesMessages` 读取消息，公共日志回调仅丢弃另一个默认日志通道。未声称原版存在等价的 Rust 便捷切片，也未将 Rust 宿主顺序等同于原版内部集合顺序。

另有独立缩减的普通规则差异：`original` 对字段名集合使用全匹配 `@rx .*`，48 条消息中 12 条不同。在两个有正文事务的阶段 2/3/5，裸 MULTIPART_NAME 和 ARGS_POST_NAMES 的 MATCHED_VAR 原版为 `sage`，Rust 为 `mint`，其余一致。原版再次执行输出一致。`reduced` 仅保留 `mint=green, sage=` 两个字段和一条阶段 2 MULTIPART_NAME 规则，原版输出 `selected=[sage]`，Rust 输出 `selected=[mint]`；无正文控制均不输出，复跑一致。根因未调查，非宿主读取失败，不归因于 #1224，也不在此修复。

复现命令及完整输入、客户端、原始输出见同目录英文 README；依次运行 `reproduce.sh exact`、`original`、`reduced`，以及列出的定向测试和文档测试。脚本比对各端保留输出，exact 额外逐字比较两端，并清理临时 Rust 示例。未归一化消息。初始适配器的计数正则操作符和缺失 C++ 头文件问题已修正，不作为引擎差异。

公开 #1224 评论 #7820384899 已独立确认其原始 On 范围（主线 `a22b9436d463fe9cc5e6675b9a810b471bf0cc52`）。不支持通用 MULTIPART_NAME 宿主选择器，不等于既有强类型参数 API 无法读取字段名。评论中的相邻禁用访问观察仅保留为未解决元数据，本任务未执行、调查或修改。此结果不关闭该事项、不证明完整 multipart 兼容性，也不替代独立审查。仅修改 Rustdoc、安全接口测试和证据，没有直接或间接受影响的 §6.4 对象；生产函数体、契约和依赖不变。
