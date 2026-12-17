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

## 集成版本精确配对实测

后续作者侧实测的集成产品版本为
`c34f440365d0985e972fa221b14ee3a8c531d610`，报告见
`evidence/integration-c34f440/REPORT.md`（中文：`REPORT.zh-CN.md`）。两份未改客户端
重新构建，并读取哈希核验一致的物理规则和输入。五种配置、60 个有序合成事务均完成；
所述有序消息及阶段成功投影 60/60 相等，包括空 RESOURCE 键持久化和后续缺失/空值读取。
同目录保留原始记录、比较输出、精确构建/版本/输入来源及 stderr。这是参与设计者证据，
不是独立验证；投影和局限明确，不宣称一般兼容。构建和比较退出状态分别记录；本次实测
未运行或宣称产品测试、Clippy 或格式检查。当前版本报告不替代历史 BEFORE 证据，原始
差异记录继续保留。

## 空键清除交互（公开报告 #7795102242）

独立组合测试在已发布版本 `9830a4007c859edbdbbc566675d508d08604147f`
发现独立失败：对规则选定的空键执行 `setvar:!RESOURCE.label` 会报错，尽管赋值、
算术及非空键清除控制正常。参与设计者 BEFORE 证据以未压缩文件保存在
`evidence/clear-empty-key-before/`；`REPORT.md` 记录源码构建的 v3.0.17/Rust
命令、夹具构造、有序结果及局限。两端使用相同的五份物理配置和输入。bare/mixed
动态清除在 Rust 失败，而 native 清除成功且后续观察为成员不存在；prefix/literal/TX
及命名 pear 控制符合其实测行为。这与未绑定 RESOURCE 赋值问题不同，后者不在范围内。

修复在规则专用清除路径使用 `ResourceCollection::bind_rule_key`，公开宿主绑定 API
仍严格校验。永久回归 `resource_empty_rule_key_can_be_cleared_across_transactions`
位于共享 `persistent_collection_integration_tests` 模块。在检查点
`bb93cd01d9596675a1622a947f1cffac68c2848f`，定向测试、完整 `modsec` lib 测试（280）
和 `resource_binding_action`（22）均通过。锁定依赖下包构建 `-D warnings` 与全部目标
Clippy 通过；nightly fmt 首次只报告该测试排版，修复后复查通过。已请求针对清除交互的
native AFTER 配对证据保存在 `evidence/clear-empty-key-after/`。在精确产品检查点
`bb93cd01d9596675a1622a947f1cffac68c2848f`，重新构建的 Rust 与未修改的已安装
v3.0.17 源码客户端对全部 70 个事务使用相同夹具和输入。参与设计者报告有序消息数组
70/70、阶段成功对 70/70；缺失、空值及重复请求头中最后值为空的清除均删除成员，命名
pear、prefix、literal 和 TX 控制仍一致。9830a400 上 BEFORE 为消息 58/70、阶段 64/70。
由于跨轮次临时文件系统不可用，输入字节从仅源码 BEFORE 证据恢复并用全部七个哈希核验；
不声称跨轮物理文件身份相同。每次配对运行中两端读取同一物理文件。这是参与作者证据，
不是独立验证；范围仅限有限合成 pass/log，不作广泛兼容声明。未影响 unsafe/FFI 或
§6.4 对象。

## 集成版本精确配对复测（2b9d25a4）

已恢复 artifact `6c13c91f-8055-4d8e-b707-4b1c20ead8f0`，并核验 SHA-256
`109dcd499acc01e2032e3e1c0bcf241fd9c2fa281d2ebfd394c2830c59107c5`。完整可检查的文本与源码证据已解压提交至
`evidence/t2104-current/`；请先阅读 `EXACT-2b9d25a4.md` 及中文版。本证据由参与设计者提供，非独立验证。两次均从精确提交、锁定依赖构建 Rust 源码客户端，并与已安装且未修改的公开 v3.0.17 源码客户端配对；每对使用相同物理规则及输入文件。覆盖 60 个请求头宏事务，以及 70 个空键写入、读取和清除事务。规则消息顺序及适用阶段成功结果分别为 60/60、70/70 一致。报告记录恢复输入字节校验、不可比较的公开接口观察、命令/版本和局限；不声称普遍兼容。没有受影响的 §6.4 unsafe 对象。本测量不替代另行记录的 Rust 构建、测试、Clippy 或格式结果。
