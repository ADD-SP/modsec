# `SecDefaultAction` 中的运行时 TX 表达式

`SecDefaultAction` 的 `setvar` 值会针对每个匹配的规则或动作，基于该事务当前的 TX 集合求值。例如，`setvar:TX.copy=%{TX.seed}` 会复制匹配规则刚刚修改的值；`setvar:TX.%{TX.seed}=plum` 会在运行时计算 TX 目标。默认动作不会在规则加载时预先计算。行为仍局限于事务和阶段。普通规则不匹配时不会应用继承默认动作；无条件 `SecAction` 会匹配并继承该动作。缺失源变量展开为空；语法错误的裸赋值（如 `setvar:TX.seed=`）仍会被拒绝。

## 有界 v3.0.17 证据

使用未修改的本机 ModSecurity v3.0.17 公共 C++ API 测量。源码归档 SHA-256：`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`；加载的 `/usr/local/lib/libmodsecurity.so.3.0.17` SHA-256：`e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`。精确物理夹具、命令、公共 API 客户端及未修改原始输出保存在 `verification/gaps/DEFAULT-ACTION-TX-SETVAR-001.md` 和关联原生证据归档中（SHA-256 `29d31f5a693588e2b65b7272cbe03d1108f8ab34b369d4838e9e438f5ea71a60`）。每个配置加载一次，并依次用于新的 POST、GET、POST 事务，处理请求头后再处理请求体；只初始化回环地址元数据，不建立网络连接。

原生消息观测包括：匹配的 POST 规则设置 `TX.seed=pear` 后，后续消息读到 `copy=[pear]`；GET 时 copy 为空。计算目标默认动作在规则设置 seed 为 pear 后写入 `TX.pear=plum`。独立夹具覆盖普通 SecRule 与 SecAction 顺序、声明前后位置、缺失与显式空值的区别，以及 phase-2 隔离。证据不涉及规则链、持久化集合或任意表达式。保留裸空值赋值拒绝作为错误路径控制。

Rust 回归命令：`cargo test --locked -p modsec --test default_action_groups default_action_setvar::`。测试断言后续普通消息展开及 TX 读取、匹配和不匹配请求、计算 TX 目标以及新事务隔离。原生消息记录不构成超出实测记录的日志一致性结论。
