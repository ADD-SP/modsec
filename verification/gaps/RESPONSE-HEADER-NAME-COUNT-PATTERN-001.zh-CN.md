# RESPONSE-HEADER-NAME-COUNT-PATTERN-001

- **类别/状态：** 未解决的语义差异；与 `RESPONSE-HEADER-REGEX-LOGDATA-001` 明确分开；T-1923 未修改此行为。
- **来源：** 合并后独立对照 #7779953515 报告了单独的 count 配置。公开规则片段为 `&RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@ge 0"`；完整原始 9 规则/12 事务配置不可用，因此配对证据将完整 count 夹具标记为重构/新建。

## 复现与观测结果

响应字段为 `X-Basket=kumquat;Content-Type=text/plain;X-Basket=nectarine` 时，公开报告观察到 anchored-name count 在原生 v3.0.17 中为 **2，Rust 在附加响应头后为 0**；消息 logdata 和 TX 中均如此。只有一个匹配字段时（包括空值字段），附加后原生为 1，Rust 为 0。phase 1 尚未附加响应头时，以及 missing/fresh 事务，两端均为 0。报告中的响应头总数和字面量 `&RESPONSE_HEADERS:X-Basket` count 相同。这是 count 行为，不是普通 value-associated `logdata` 差异。

重构矩阵使用 ID 895102/895202/895302，在 phase 1/2/3 共 22 个有序用例（每配置 66 个快照），包括预附加/阶段间附加、重复/反转、单字段、空值、负例、missing 和 fresh 控制。基线与候选观测不变：66 个完整快照中 26 个相同、40 个不同。两端读取相同物理 config/cases/key 文件。原始数据和复现脚本见 `verification/gaps/evidence/T1923/paired.tar.gz`；SHA-256 `07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`。参照为已安装、未修改的 ModSecurity v3.0.17。完整原始配置/输入归档不可用，因此不宣称重构运行精确复现了公开报告全部 20/36 个 count 差异。

未修改 count 行为。此记录必须与 logdata 和单独的 count matched-name 格式差异（`RESPONSE-HEADER-NAME-COUNT-MATCHED-NAME-001`）分开。没有 Gap 关闭或兼容性结论。

## 集成主线后续观察

以公开报告来源重建输入，在当前主线父提交 `1e40bc75ac8961c8f5174e39a0794acd00ea228a` 和候选 `cfe96a59bcfcaf11cff1d948f6c829990440a0d1` 上重建运行后，仅数值 count 记录在 66 个快照中均与原生/Rust 精确一致。较早主线集成前候选 `4796d030d07de335d6ab880f95bb4c0a9969786c` 曾显示重建的 anchored-name count 为 Rust 0、原生 1/2；但该行为在当前主线父提交已被修正，且不由 T-1923 改动。带名称的 `counts` 配置仍在正则匹配名拼写及对应 TX 名字段上存在差异，由独立记录 `RESPONSE-HEADER-NAME-COUNT-MATCHED-NAME-001` 追踪。证据及原始输出见 `verification/gaps/evidence/T1923/current-main/`。完整原始私有 9 规则/12 事务输入不可用，且此为作者参与的重建证据；本 Gap 保持开放，等待精确原始输入重放/独立验证，不归因于 T-1923，也不声称关闭。

另将来源重建的公开 #923 `counts.conf` 及全部 12 个公开事务在精确当前主线父提交和候选上重新构建运行（每版本 36 个快照）：原生/Rust MSG+TX 完全一致均为 36/36。这确认先前数值 count 差异在当前主线的该公开恢复输入上已不再出现；未判定由哪项中间主线变更带来此行为。T-1923 未改计数语义。原始配对输出及复现脚本见 `verification/gaps/evidence/T1923/current-main/public-recovery/`；未恢复私有原始夹具，仍待独立确认。

## T-2673：#1272 后新的限定排除证据

在 `dd33f44312c7eb75878142b81898e922a3695c55`，作者通过公开 API 与附录 A 核实的
未修改 v3.0.17 对照，33 个普通 X-Plant 事务在阶段 1/2/3/4 未发现差异。分别在阶段 1 前、
1/2 间、2/3 间附加头，覆盖重复/反序、混合物理大小写两种顺序、单个/空值/仅小写、无关、
缺失/新事务及复用。实际锚定名称计数在重复/混合大小写时为 2，单个/空值/仅小写为 1，
附加前或缺失为 0；混合大小写两种顺序附加后均保留 pear 谓词。字面计数、总计数单列对照。
回调及保留的 ID/消息/logdata/标签、后续 TX 读取逐字一致（每端 1870 行）；Rust 公开
TX 读取断言也通过。

精确规则/输入、独立客户端、原始输出、命令、摘要及永久回归见 `verification/response-plant/`。
不修改生产代码，也不重复仅元数据计数命名修复；仅排除当前版本限定输入中的已记录现象，
不证明任意响应语义，也不声称精确重放不可获取的私有原始输入。独立确认待完成，保留历史
记录与 open 状态；不归因 T-2673 根因修复，不关闭 Gap。
