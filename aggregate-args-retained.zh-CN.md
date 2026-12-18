# 聚合参数匹配文本

普通的单一 `ARGS` 规则中，保留的 `msg`、`logdata` 和 `tag` 内
`MATCHED_VAR` / `MATCHED_VAR_NAME` 展开使用最后一个成功的来源名称组。
查询、表单及生成的 JSON 叶值共用此投影。重复名称按首次来源出现位置
进行 ASCII 大小写不敏感分组；不匹配的项也可以确定组的位置。

本修复不改变捕获、候选求值或 TX 动作重放。尤其是交错重复名称的
TX 调度仍是已知差异。链、`multiMatch`、目标更新和联合选择器不在
本修复范围内。参见[证据及限制](verification/evidence/T2782-args-json/REPORT.md)。
