# 普通双引号 `logdata` 动作值

指令语法支持普通的双引号 `logdata` 动作值，包括值中嵌套引号的标签文本；同时保留对无关的嵌套双引号 `msg` 值的既有拒绝行为。这是范围有限的语法兼容增量，不改变 `logdata` 展开或保留字节语义。

回归仅使用本地无害 GET/pass/log 规则。永久记录、精确夹具范围、原生 3.0.17 环境及其局限见[ORDINARY-QUOTED-LOGDATA-001](../verification/gaps/ORDINARY-QUOTED-LOGDATA-001.md)。独立的保留字节读取问题见[保留 logdata 字节](retained-logdata-bytes.zh-CN.md)。

运行 `cargo test -p modsec --test grouped` 执行分组集成测试。相关回归模块是 `message_logging::quoted_logdata`，包含合成标签的接受用例、无关拒绝控制及两个提供的惰性标签记录。该定向证据不代表对 ModSecurity 的普遍兼容性结论。
