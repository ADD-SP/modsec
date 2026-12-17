# 普通规则跨通道诊断时序（T-2554）

## 复现

离线使用未修改的 ModSecurity 3.0.17 公开 API 和 Rust 公开 Observer：

```sh
python3 verification/diagnostic-chronology/run.py
python3 verification/diagnostic-chronology/compare.py
cargo test -p modsec --test message_logging --locked diagnostic_chronology
```

`run.py` 创建私有临时目录，仅在其中使用固定文件名 `garden.debug`，退出时
删除自己的目录。规则和请求均为内存中的普通合成花园标签。没有外部流量、
真实数据、原生源码修改、插桩、钩子或特殊策略。版本与发布包哈希仅按白名单
记录在 `evidence/versions.txt`，保留继承的 Cargo 设置。C++ 编译使用
`g++ -std=c++17 -Wall -Wextra -Werror` 和
`pkg-config --cflags --libs modsecurity`；缩减案例另加 `-DREDUCED`。

## 观测和最小反例（§5.5）

公开报告为 #1225 评论 7820074512。本次新复现基线：
`a22b9436d463fe9cc5e6675b9a810b471bf0cc52`，未使用旧制品。
双方加载相同完整规则（`garden.conf` 或 `reduced.conf`），各自依次执行
`/garden` 的 GET/POST/GET。C++ 内存规则另配置固定私有目的地和级别 9；
Rust 用加载后的 `RuleProcessing` Observer 阈值，不配置文件目的地。

原生日志回调入口仅读取该私有诊断文件；请求头阶段返回后再次读取。
每次只输出新增行，因此不用插桩，也不把保留消息误当回调，即可观测实际
日志投递相对现有诊断的顺序。读文件不调用引擎。`at_log` 和 `at_finish`
只是观测边界，不是虚构的原生事件类型。

两条规则的最小案例：被配置移除的 iris，随后是活动 fern pass/log。
GET 时，原生跳过与求值诊断在 fern 回调入口已经可见；基线 Rust 则先投递
fern，求值器返回后才重放跳过与求值。普通案例另加尾部被移除的 lily，以区分
前后位置。完整原始输出保留在仓库；`normalized.json` 保留跨通道语义顺序和
事务序号，仅去掉原生非确定性前缀。

`rust-before*.raw` 是在隔离容器中的基线上新生成的，只加入公开客户端及常量
夹具，没有引擎修改。命令为
`cargo run -p modsec --locked --example diagnostic_chronology [-- --reduced]`。
第一版客户端只处理到请求头；现版另打印随后四个阶段结果，不影响请求头
时序观测。修复后，两案例跳过/求值/投递顺序一致；现版五阶段均继续，保留
消息不变。

## 修复、永久覆盖和局限

`RuleDebugTrace` 在既有求值边界即时投递，共用阶段诊断写入函数。被移除规则
仍不可执行，不重放匹配、动作、保留或实际投递。首次诊断写入失败保留给阶段
调用方，不重试求值。回调 unwind 继续隔离。仅诊断通道内部的顺序不变。

类型化 `message_logging::diagnostic_chronology` 模块覆盖阶段 1–5、ID/标签/消息
移除、四阈值、log/nolog、GET/POST/GET 隔离、继续执行、回调/保留身份和重复
终结无副作用。Rust 矩阵明确开启响应体求值。#1225 的全部既有断言保留，
包括全部移除、空阶段、引擎关闭、重复调用、错误输入、回调 unwind 和连接
顺序控制。原生配对范围较小：仅请求头阶段花园标签移除，不代表整个矩阵均
做了原生配对。

这不是完整级别 9 诊断兼容：值/操作符细节、链、控制、多重匹配、自定义动作、
连接阶段求值、原生重复求值语义和混合运行时 skip/marker 行为仍在范围外。
保留汇总仍在阶段末描述保留消息，不是实际投递事件。作者对照不代替独立
审查或集成确认。

§6.4 直接/间接清单：未识别出受影响的 unsafe 对象。改动仅为安全 Rust 诊断
投递和元数据；FFI 参数、所有权、生命周期、不变量、泛型约束、依赖和 unsafe
契约均不变。
