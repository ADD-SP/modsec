# `@rxGlobal` 的动态事务模式

`%{...}` 操作数会在每个事务中、分派给 `@rxGlobal` 前展开。例如，先执行 `SecAction "id:1,phase:1,pass,nolog,setvar:TX.pattern=^GET$"`，再执行 `SecRule REQUEST_METHOD "@rxGlobal %{TX.pattern}" "id:2,phase:1,deny,status:403"`，会拒绝 GET，而 POST 不匹配。`@rxGlobal` 仍使用全局匹配器，并未改用普通 `@rx` 语义。字面操作数保持原行为，规则不可变，展开值属于各自事务。

对公开 v3.0.17 的验证使用普通模式 `^GET$`，依次在独立事务中测试 GET、POST、GET；结果分别为拒绝/411、通过/200、拒绝/411。复现探针见 `verification/gaps/RXGLOBAL-TX-PATTERN-001/README.md`。Rust 公开 API 回归覆盖 TX 普通标签的匹配与不匹配、读回及新事务隔离。本次不改捕获或 FFI。
