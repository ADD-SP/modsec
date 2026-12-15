# 标识符与阶段关键字大小写

普通 `SecRule` 和 `SecAction` 语句中的内置标识符及阶段动作名（`id`、`phase`）不区分 ASCII 大小写。此规则仅适用于关键字名称，不会改写其值。例如，`iD:93101,pHaSe:1,pass,log,msg:'Apple-ID-PHASE'` 会原样保留消息。`PHASEX` 等无法识别的名称仍会报错。此行为不表示其他动作名称也不区分大小写。

兼容性夹具及 v3.0.17 实测结果见 `verification/gaps/IDENTIFIER-PHASE-CASE-001.md`。
