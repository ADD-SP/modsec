# RESPONSE-HEADER-NAME-COUNT-MATCHED-NAME-001

- **类别/状态：** 构造 count 对照中未解决的保留元数据格式差异；与数值 named-count 差异 `RESPONSE-HEADER-NAME-COUNT-PATTERN-001` 和 logdata 关联差异 `RESPONSE-HEADER-REGEX-LOGDATA-001` 分开。
- **输入/规则：** 重构普通规则目标为 `&RESPONSE_HEADERS_NAMES:/^X-Basket$/` 并保留 `%{MATCHED_VAR_NAME}`；T-1923 配对证据包含合成的单字段/重复/missing 响应头用例。
- **观测：** 原生格式化为 `RESPONSE_HEADERS_NAMES:regex(^X-Basket$)`；Rust 为 `RESPONSE_HEADERS_NAMES:/^X-Basket$/`。重构 `counts` 矩阵的 66 个快照中，纳入此观测后完整输出 66 个均不同；基线与候选 Rust 输出相同。数值 count 语义另行追踪。
- **证据：** `verification/gaps/evidence/T1923/paired.tar.gz`，SHA-256 `07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`；包含构造规则夹具、原始结果、源码和命令。以上为重构对照，不是不可用的完整原始 count 夹具。

未修改生产行为；未声称已查明根因或兼容性问题已关闭。测试矩阵有限、本地执行且只使用普通合成标签。

## 集成主线后续观察

当前主线来源重建配对矩阵（`verification/gaps/evidence/T1923/current-main/`）确认，构造的带名称 count 记录在 66/66 个完整快照中仍有差异，原因是原生正则规范名称拼写与 Rust 斜线正则拼写不同，并影响相应 TX 名字段。单独的数值 count 控制一致。此项仍是独立、未解决的格式观察；精确原始私有夹具不可用，作者参与的矩阵不构成独立关闭。
