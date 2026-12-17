# Rule-message channel policy

`Transaction::messages()` remains the engine's retained rule-message inspection API. For each returned record, `Transaction::message_visibility()` provides an ordered typed projection of ordinary server-log and audit-retention policy. This is host semantics only: the engine neither writes a server log nor serializes/emits audit bytes. The `audit_retained` field is independent of server-log visibility and is false for `noauditlog`.

A current scope limitation is that the retained `messages()` collection is populated only for rules with server logging enabled. Therefore a `nolog,auditlog` match has no record in this projection, even though native v3.0.17 retains it in both public channels. This API does not claim complete native-compatible projection until audit-only records are represented independently.

## 中文

`Transaction::messages()` 仍是引擎保留规则消息的检查接口。`Transaction::message_visibility()` 按相同顺序为每条返回记录提供普通服务器日志与审计保留策略的强类型投影。这仅描述宿主语义：引擎不会写服务器日志，也不会序列化或输出审计字节。`audit_retained` 独立于服务器日志可见性；`noauditlog` 时为 false。

当前范围限制：只有启用服务器日志的规则才会进入 `messages()`。因此，`nolog,auditlog` 匹配不会出现在该投影中，尽管原生 v3.0.17 会将其保留在两个公开通道中。在独立表示仅审计记录之前，此 API 不声称完整兼容原生投影。
