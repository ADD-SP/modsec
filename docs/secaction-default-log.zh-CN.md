# `SecAction` 与阶段默认日志

普通 `SecAction` 声明未包含 `log` 或 `nolog` 时，采用其所在阶段 `SecDefaultAction` 的日志选择。`SecAction` 上显式声明的 `log` 或 `nolog` 优先。该继承只决定是否投递主要消息，不会替换声明中的动作，也不会停止规则执行、事务更新、记录保留或后续规则运行。

这与不含更新动作的 `SecRule` 不同；本规则不会改变其匹配行为或默认动作处理。默认值按阶段隔离。v3.0.17 对照及范围见 `verification/gaps/T1757-secaction-default-log.md`。

继承的 `nolog` 仅控制主要保留消息/回调路径。声明中的 TX 赋值仍会执行，后续规则仍可读取；新事务不会继承这些值。空标签仍遵循既有 SecAction 标签规则；继承不会使空标签变为非空。专项回归并未声称覆盖每一种标签/更新组合。
