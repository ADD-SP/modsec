# RESPONSE-HEADER-PATTERN-CASE-ASSOCIATION-001

- **类别/状态：** 未解决的选择器/候选语义差异；不属于 T-1923 的 logdata 修复范围。
- **公开观测：** 合并后证据评论 #7779953515 报告五个标签快照还出现大小写变体谓词差异。重构的精确规则为：

```apache
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@streq kumquat" "id:894104,phase:1,pass,log,msg:'p1kumquat',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1kumquat',setvar:TX.p1kumquat=%{MATCHED_VAR},setvar:TX.p1kumquatn=%{MATCHED_VAR_NAME}"
```

输入顺序为 `x-basket=kumquat;X-Basket=nectarine`。原生保留规则 894104 及其效果；Rust 不保留该规则。phase 2、phase 3 对应规则为 894204/894304。重构矩阵共有五个累计差异：`case-variant-pre` phase 1/2/3 与 `case-variant-between` phase 2/3。未声称已查明根因。

## 证据及范围

基线/候选原始配对结果和读取相同文件的复现程序位于 `verification/gaps/evidence/T1923/paired.tar.gz`（SHA-256 `07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`）。完整原始夹具不可用；此规则/输入明确作为重构观测保存。原生观测及 Rust 差异在 T-1923 修复前后均未变化。该范围修复解决的是单独的 retained-logdata 关联问题；没有更改此选择器谓词。

此问题必须与命名响应头 count 记录以及 `RESPONSE-HEADER-REGEX-LOGDATA-001` 分开。问题尚未解决，也不代表一般的大小写不敏感匹配结论。

## 集成主线后续观察

来源重建的公开报告大小写变体输入已在当前主线父提交 `1e40bc75ac8961c8f5174e39a0794acd00ea228a` 与候选 `cfe96a59bcfcaf11cff1d948f6c829990440a0d1` 上重新运行。两个版本均未观察到先前谓词遗漏（规则 894104 及 phase 变体）；候选五个累计快照中的剩余差异仅为规则 894105/894205/894305 logdata 的独立正则匹配名格式差异。该主线行为早于 T-1923。保留历史公开观察与本次版本结果，不混为一谈；原始完整私有源夹具不可用，不声称独立关闭。详情/原始输出：`verification/gaps/evidence/T1923/current-main/`。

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
