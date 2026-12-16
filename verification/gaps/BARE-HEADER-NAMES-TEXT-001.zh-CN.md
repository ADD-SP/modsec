# BARE-HEADER-NAMES-TEXT-001：保留文本中的无键请求/响应头名称宏

- 类别/状态：已测语义差异；部分实现，原生选择顺序边界仍开放。
- 范围：无键 `REQUEST_HEADERS_NAMES` 与 `RESPONSE_HEADERS_NAMES` 在保留的 `msg`/`logdata`、`setvar:TX.*` 副本及后续 TX 读取中的行为；仅合成标签。
- 原始报告：PR #751 评论 7755572521，Rust `f293e37c41e758f8fb55fd06ff363c6b05bf458a`；加载成功后返回 `State(InvalidMacro("REQUEST_HEADERS_NAMES"))`。检索时原归档 ID `3f9d9103-974a-4296-b74c-8ea4419d2938` 不可用，因此未恢复原始输入/客户端。评论及来源信息保存在 `evidence/bare-header-names/author-measurements.tar.gz`。
- 新的作者侧证据（非独立）：归档 SHA-256 为 `e0b6f02c726a036a2ea9e64cf0c0162890234c1a0642acf88fed55dc5d688aaa`；包含两端客户端、共享物理 `transactions.tsv`、配置、原始结果、环境、源码摘录、双语观察及 `run.sh`。在任务镜像中解压后，以 Rust SHA `ce3c54ddb0ceea1d4e60b79233b3e1d3a8cb9afb` 执行 `bash run.sh /workspace`。参照为未修改的本机 ModSecurity v3.0.17，使用 C++17；输入均为本地合成事务。
- 夹具：同一规则集、24 个新事务；缺失/单项/新事务、两个标签反序、重复/大小写混合名称、Host 首尾、空值、4/10/11/12/14 个不同标签；phase 1/3/5；直接选择器与计数分别于文本插值测试。原生通过进程内公开事务 API（无套接字）；Rust 在 phase 1 后才附加响应头。
- 观察：普通无键插值解析集合中的名称而不是头值。已测小型用例中两端一致：首个提供的标签（`Pear,Kiwi` -> `Pear`；反序 -> `Kiwi`），重复名称仍取首个名称，缺失/新事务为空；请求值在后续阶段仍可见；响应宏 phase 1 为空、phase 3/5 有值。各引擎内部的 `msg`、`logdata`、TX 副本/读取一致。24 组中直接选择器及计数控制项一致（包括重复计数）。这些事实不证明选择器顺序或匹配上下文。
- 已确认的开放差异：原生集合基于 `unordered_multimap`，选择首个解析成员；它并不总是最先附加的头。对 12 个标签 `[Pear,Kiwi,Plum,Fig,Apple,Banana,Cherry,Lemon,Melon,Peach,Apricot,Grape]`，原生取 `Lemon`，当前 Rust 取 `Pear`；反序时原生取 `Fig`，Rust 取 `Grape`。14 项时原生取 `Lemon`/反序 `Banana`，Rust 取 `Pear`/`Orange`。差异会传递至保留文本和 TX 读取。实现不改头候选顺序来处理该差异；不对任意集合大小/平台作兼容性承诺。
- 不支持的标记不同于缺失输入：原生在加载时拒绝独立的 `FRUIT_UNSUPPORTED` 宏；Rust 当前加载成功，随后 phase 1 返回 `State(InvalidMacro("FRUIT_UNSUPPORTED"))`。不对未知变量一般行为作声明。
- Rust 回归：`cargo test --locked -p modsec --test header_name_selectors`；测试将带键选择器与裸文本投影分开，并覆盖缺失、重复标签、阶段边界、反序及新事务。归档中的 12/14 标签差异明确保留为开放问题，不视作通过。
- 限制：作者侧配对观察，仅适用于指定夹具及本机 v3.0.17/GCC/libstdc++ 环境；不声称干净构建或独立验证。未改变集合顺序、宿主挂接、重复 KEYED 优先级（#764）或匹配上下文。
