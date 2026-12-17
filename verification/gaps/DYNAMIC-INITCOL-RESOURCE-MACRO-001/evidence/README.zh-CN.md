# T-2104 作者侧 BEFORE 对照

此证据由参与设计者 agent-4970 提供，不是独立验证或验收。
实测 Rust 基线为任务 workspace.base：
`b23289e6502afcd9ecd9aa56220e2dfe5964bd8d`。
已完整阅读 #1007 公开讨论（含 #6383360210），重新构造普通水果标签例子，
未使用旧归档；并非声称原始文件逐字相同。产品未修改。

两个源码编译客户端读取 /tmp/t2104-evidence 下同一物理配置和输入。
五份配置各十二个独立事务；每份配置重新创建引擎，同份内共享规则和集合。
URI、方法、版本、请求头顺序、返回值及有序消息见原始 TSV 和 JSON。
本机仅处理内存合成事务，不产生网络流量，不调用干预接口，不插桩。
Rust 连接上下文为默认值，native 用合成回环地址；规则不观察连接字段。

两端均加载成功。动态 bare/prefix/mixed 共 36 个 Rust 请求头求值返回
InvalidMacro，之后请求体阶段 PreviousExecutionFailed。native 全部执行成功。
GET 已匹配的方法消息仍被保留。literal/TX 共 24 个事务的有序消息完全相同。
native 分别写入 quince 和空标签后，后续事务可以读取；fig 未写入所以为空。
重复请求头顺序影响选择：quince,fig 读空；fig,quince 读 plum。
大小写混用相同。空,fig 读空；fig,空 读 plum。缺失和显式空均可读取此前空标签写入。
这是有限输入内的最后值选择观测，不是任意输入兼容性证明。
native 未直接提供这里使用的绑定键读取；通过后续规则可见值推断，
Rust 单独的键读取不算两端可比结果。

规范化保存规则 ID、消息、logdata 顺序及原始方法返回值，不伪造缺失字段。
native 原始 stderr 保留合成随机事务 ID；不声称错误日志文字或 ID 对齐。
初始适配器跨配置复用 native 引擎造成状态串联，已弃用并在修正后重跑所有 native
事务；初始 Rust Header::new 编译错误修正为公开字段后重建重跑。
这些不是产品错误。最终已知答案断言通过，但动态兼容性失败。

复现：`bash reproduce.sh /workspace b23289e6502afcd9ecd9aa56220e2dfe5964bd8d before`。
脚本新建本地干净源码副本和独立 target 目录，native 用 pkg-config。
版本、参数、哈希、完整局限见 README.md、versions.txt 和 input-sha256.txt。
未执行产品测试、Clippy、格式检查、覆盖率、官方套件或验收。
未覆盖阶段 3–5、审计、到期、任意字节、非键选择器等。
所有物理输入保留不变；收到具体生产检查点请求后以相同文件测 AFTER。
