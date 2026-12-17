# 显式阶段默认动作与 TX 转换

即使对应的 `SecDefaultAction` 在配置中较晚出现，显式阶段的默认转换也会应用于匹配规则所检查的值。例如，阶段 1 的规则将 `TX:fruit` 与 `apple` 比较，而后续阶段 1 默认动作包含 `t:lowercase` 时，存储值为 `ApPlE` 仍可匹配。转换作用于匹配输入，不会改写已存储的 TX 值。规则局部的 `t:none` 会重置继承的转换；追加的局部转换仍按原有顺序执行。

参见 [T-1108 兼容性证据](../verification/gaps/T-1108-phase-default-tx-transform.md)，了解 v3.0.17 对照测量、范围和回归命令。本说明仅适用于显式阶段，不规定隐式阶段选择或动作执行顺序。

默认转换与规则局部转换按声明顺序组合。规则局部转换不会因为也出现在 `SecDefaultAction` 中而重复执行；多个显式声明的相同转换不会去重。规则局部 `t:none` 会在其所在位置清除已累积序列。Fruit 标签的 `hexEncode` 观测及实现范围记录在 [DEFAULT-TRANSFORM-001](../verification/gaps/DEFAULT-TRANSFORM-001.md)。

未指定 `phase` 动作的规则，其转换继承依据实际调度的请求头阶段（阶段 1），而非最近声明的默认阶段。显式阶段规则使用对应阶段的转换；链式续项继承父规则阶段。这与其他默认动作元数据沿用的选择方式相互独立。普通隐式阶段差异及仍待完成的对照记录见 [DEFAULT-IMPLICIT-PHASE-TRANSFORM-001](../verification/gaps/DEFAULT-IMPLICIT-PHASE-TRANSFORM-001.md)。
