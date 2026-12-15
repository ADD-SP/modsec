# `ARGS_NAMES` 数值计数

- **状态：** 已修复规则准入；等待独立重放。
- **发现与更正：** PR #706 早期说明错误地把原生 XML fixture 第 13 行描述为 `&ARGS @streq`。保留的精确 `OnlyArgs` fixture 第 13 行实际是 `SecRule &ARGS_NAMES "@ge 0"`（第 12 行是 `&ARGS "@ge 0"`）。原生 v3.0.17 接受该 `ARGS_NAMES` 计数规则，并在阶段 2、3、5 执行。Rust 基线以 `unsupported count target` 拒绝此目标；已移除错误的字面 `@streq` 范围。公开来源：PR #705 证据评论 7752144306；不可变 T-1284 来源 `e615e1d31f182a7257e95f71473ea7def24c2a44` 中的 `verification/gaps/XML-ARGS-STAGES-001.md` 和 `xml-args-stage-fixtures/`。
- **保留证据：** `ARGS-NAMES-COUNT-001-original.conf` 是原始 `xml-OnlyArgs.conf` 文本 fixture；`ARGS-NAMES-COUNT-001-fruit.xml` 是其中普通的 `<root><fruit>apple</fruit></root>` 请求体；`ARGS-NAMES-COUNT-001-native.raw.txt` 是保留的原生输出。SHA-256：配置 `7140be94810ac04d6447647dfb8f8f635a095a6dba5243cf2bae79225bc23041`；请求体 `2c3a74e73a43ec3c69e9a73ebf97a0fd78561de148918376b577130271a1640f`；原生输出 `132be8b46473f17e2789ffa8f0899d59f290a934f382f85f9759f7c31c2574db`。原始原生归档 SHA-256：`a947914c84b74d700f82a3a5fe7da01add7e105fdcc5d736c32d8b55bdb1872a`；来源记录的原生复现命令为 `cd verification/gaps/xml-args-stage-fixtures && ./reproduce.sh`（本次不执行归档中的脚本）。
- **最小回归：** `SecRuleEngine On\nSecRule &ARGS_NAMES "@ge 1" "id:98101,phase:2,pass,nolog,setvar:tx.phase2=matched"\nSecRule &ARGS_NAMES "@ge 0" "id:98102,phase:5,pass,nolog,setvar:tx.phase5=matched"\n`。永久测试分别使用一个普通 `fruit=apple` 参数和新的空事务；阶段 2 检查名称计数恰为 1；阶段 5 检查原生 fixture 的 `@ge 0` 计数行为，包括新的空事务。附近负向用例确保 `&ARGS_NAMES` 仍拒绝字面 `@streq`；既有 `&ARGS @streq` 拒绝断言也保留。Rust 测试没有复现 XML 解析。
- **实现：** 将内置 `ARGS_NAMES` 加入既有请求计数目标识别；数值比较复用现有请求计数求值器。不新增字符串操作符、XML 解析器、FFI 或其他集合准入。
- **证据边界：** 本次没有使用同一物理规则文件和输入配对运行原生与 Rust 客户端。保留来源报告了原生阶段观测及此前 Rust 加载拒绝；新增阶段 2/5 Rust 测试是定向回归，不是配对重放。本文不声称 `&ARGS` 字面相等兼容。等待独立验证，记录保持开放。
- **检查：** `cargo test --workspace --locked`；稳定版锁定 Workspace 构建并启用 warnings-denied；Workspace Clippy 并启用 warnings-denied；nightly 格式检查。最终 head 的每项命令和结果需记录于 PR #706。

## 日志阶段 URI 查询可见性回归（T-1331）

- **发现：** 公开 #706 后续报告（引用 `#7752679600`，基于 `b611a4c4d982cb79327cae7d629303768c7500c7`）描述 `GET /fruit?fruit=apple` 与 `GET /fruit`，阶段 2 和 5 使用 `&ARGS_NAMES` 数值规则。报告称较晚阶段 Rust 规则 `98104` 计数为零，而原生规则 `98103` 计数为一。此前设计检查识别了阶段 5 调用路径，但不是独立运行时证据。
- **根因：** URI 查询参数保存在事务所有的存储中，并由 `process_phase_once` 投影；日志阶段直接使用响应体快照调用 `process_phase_once_with_request`，请求中未保留已解析的查询源。共享阶段求值器现在仅在宿主请求没有显式查询参数或 legacy 参数时，将保留查询转换为借用描述符投影到传入请求。这样保留响应快照、阶段屏蔽行为，并在求值后恢复所有权存储。
- **回归：** `crates/modsec/tests/transaction_readback.rs::args_names_count_is_numeric_in_phases_two_and_five_and_preserves_operator_limits` 现在要求 `GET /fruit?fruit=apple` 在阶段 2、5 对精确 `@eq 1` 匹配；独立的新鲜 `GET /fruit` 事务在两个阶段均不得匹配。现有 `&ARGS_NAMES @streq` 拒绝断言保留。
- **验证边界：** `cargo test -p modsec --test transaction_readback` 在 `0e021e8fa2b4b4514fe069cd5ebfd2e90653a3ae` 上通过（8 项）。提供的报告指出先前补充材料仅原生侧带请求头；本轮未执行同一规则文件、双方无请求头的原生配对重放。因此尚未独立确认新行为与原生 v3.0.17 一致；确认前须保存原始/最小化跨引擎观测、适配器源码及其哈希。本轮未重跑重复名称计数或普通 `ARGS`/combined-size 控制。
