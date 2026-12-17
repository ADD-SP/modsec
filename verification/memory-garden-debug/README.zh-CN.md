# 普通内存调试：花园赋值与回读

基准为未经修改的 `/usr/local` ModSecurity v3.0.17 (Linux)，pkg-config
版本为 3.0.17。发布归档 SHA-256：
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
Rust 基线为 `74714e10bf067f24efd3fb364777d8e05226130b`。

全新 C++ 客户端只使用已安装的公开头文件，按可信
`test/common/custom_debug_log.{h,cc}` 覆盖两个 write 方法及返回 9 的
getDebugLogLevel，通过公开 RulesSet(DebugLog*) 注入内存接收器。
可信 regression.cc 的映射先加载调试级别。继承的已配置阈值仍控制事务回调。
未执行官方 runner、读取夹具、使用其他程序调试输出、修改原版或插桩，
没有文件调试或网络通信；仅使用原创惰性花园标签及回环地址字符串。

首次原版客户端成功运行先于所有新增 Rust 测试。最终客户端还将公开
RuleMessage 回调写入同一内存流，不使用 stderr 回退。执行连接、URI、
请求头、请求体、日志阶段；未提供响应。初始化事件带显式事务 ID 和空 URI。
展示的阶段返回值均为 1，每次加载两条规则，最终 stderr 为空。

两端逐字加载 garden.conf；显式 0、4、9 级均先添加相同
`SecDebugLogLevel N\n` 前缀，默认不添加。Rust 加载后另行开启宿主观察阈值，
因为数值文件配置本身不启用这个 Rust API。所有运行均无文件目标。
GET/POST/GET 共享规则集但不共享事务。

复现命令与英文版 README.md 中完全相同。native.out 保留原始内存回调和返回值；
rust-before.out 保留原谓词的失败，rust-after.out 保留修复后的公开 API 测试。
compare.py 核对 12 个带标签事务的有序规则结果子集、阈值、规则 ID 和匹配结果。
回归另行断言阶段/结果/服务器消息顺序、保留消息规则 ID、TX 回读、nolog、
非法宿主调用顺序、非法配置、独立 ID 及默认无文件。Rust 不透明 ID 按事务序号映射，
不归一化输入、标签或规则 ID。原版使用显式 ID，不丢弃时间或随机 ID。

原版在 pass/setvar 规则后报告结果；旧 Rust 谓词只接受 pass，导致赋值规则结果
遗漏，但回读结果正常。修复只放宽安全的调试资格谓词，不改变求值、动作、用户观察器、
服务器消息、文件配置或错误。永久记录见
verification/gaps/MEMORY-DEBUG-SETVAR-RESULT-001.md。
完整原版流仍更广，包括初始化、URI、操作符、动作、值及日志诊断；Rust 的阶段结束和
消息保留摘要属于 Rust 自有内容。链、multiMatch、独立动作、其他动作族、响应及全部级别
不在本次等价声明范围。父 Gap 继续开放。头文件和编译参数来自 pkg-config，未额外设置
ABI 宏；生产 Rust 不链接此基准客户端。无依赖更新或直接、间接受影响的 unsafe 对象。
