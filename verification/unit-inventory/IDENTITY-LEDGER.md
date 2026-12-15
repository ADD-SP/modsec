# Paired report identity ledger / 配对报告身份账本

The declared-case ledger keys each row by the identity **values** `(category, path, ordinal)`. Python dictionary iteration yields field names, not field values; converting an identity dictionary directly to a tuple made unrelated fruit fixtures appear to share one identity and prevented observations from attaching to their declared cases. Comparisons are emitted in stable lexicographic identity order; the declaration ledger retains discovery order. Distinct relative paths remain distinct even when basenames and ordinals match.

声明用例账本按身份**值** `(category, path, ordinal)` 为每行建立键。Python 字典迭代产生字段名而非字段值；直接将身份字典转为元组会令不同的合成果测试例看似拥有同一身份，并阻止观测结果关联到其声明用例。比较结果按身份字典序稳定输出；声明账本保留发现顺序。相对路径不同的文件即使 basename 和序号相同，仍视为不同身份。

The focused tests use synthetic operator `contains` and transformation rows only. They cover paired sibling rows, missing siblings, duplicate identities, ambiguous discovery positions, malformed rows, unexpected rows, and preserved producer reliability/assertion evidence. Existing evidence potentially affected: any prior `unit-inventory/paired_report.py` output's unique identity and per-declaration attachment/accounting fields. Raw producer observations and discovery inputs are not changed; reports must be regenerated from those retained inputs where relevant.

定向测试仅使用合成 operator `contains` 和 transformation 记录，覆盖成功配对、缺失 sibling、重复身份、发现位置歧义、格式错误、意外记录，并检查 producer 可靠性及断言证据保留。可能受影响的既有证据：此前由 `unit-inventory/paired_report.py` 生成的身份去重统计、逐声明关联和核算字段。原始 producer 观测及发现输入未修改；相关报告应使用保留的原始输入重新生成。
