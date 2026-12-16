# RESPONSE-HEADER-NAME-COUNT-PATTERN-001

- **类别/状态：** 未解决的语义差异；与 `RESPONSE-HEADER-REGEX-LOGDATA-001` 明确分开；T-1923 未修改此行为。
- **来源：** 合并后独立对照 #7779953515 报告了单独的 count 配置。公开规则片段为 `&RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@ge 0"`；完整原始 9 规则/12 事务配置不可用，因此配对证据将完整 count 夹具标记为重构/新建。

## 复现与观测结果

响应字段为 `X-Basket=kumquat;Content-Type=text/plain;X-Basket=nectarine` 时，公开报告观察到 anchored-name count 在原生 v3.0.17 中为 **2，Rust 在附加响应头后为 0**；消息 logdata 和 TX 中均如此。只有一个匹配字段时（包括空值字段），附加后原生为 1，Rust 为 0。phase 1 尚未附加响应头时，以及 missing/fresh 事务，两端均为 0。报告中的响应头总数和字面量 `&RESPONSE_HEADERS:X-Basket` count 相同。这是 count 行为，不是普通 value-associated `logdata` 差异。

重构矩阵使用 ID 895102/895202/895302，在 phase 1/2/3 共 22 个有序用例（每配置 66 个快照），包括预附加/阶段间附加、重复/反转、单字段、空值、负例、missing 和 fresh 控制。基线与候选观测不变：66 个完整快照中 26 个相同、40 个不同。两端读取相同物理 config/cases/key 文件。原始数据和复现脚本见 `verification/gaps/evidence/T1923/paired.tar.gz`；SHA-256 `07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`。参照为已安装、未修改的 ModSecurity v3.0.17。完整原始配置/输入归档不可用，因此不宣称重构运行精确复现了公开报告全部 20/36 个 count 差异。

未修改 count 行为。此记录必须与 logdata 和单独的 count matched-name 格式差异（`RESPONSE-HEADER-NAME-COUNT-MATCHED-NAME-001`）分开。没有 Gap 关闭或兼容性结论。
