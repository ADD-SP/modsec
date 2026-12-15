# `SecDefaultAction` 中独立的阶段参数

引擎接受原版 v3.0.17 的常规形式 `SecDefaultAction phase:1 "pass,log,t:lowercase"`，也接受整列表形式 `SecDefaultAction "phase:1,pass,log,t:lowercase"`。阶段选择器指定默认动作所属阶段；引号列表中的动作和转换照常解析。无效的未加引号邻接内容、无效阶段和无效动作名称仍会导致加载错误。

可执行回归使用合成水果标签，对比继承的小写转换与规则本地 `t:none` 重置。本测试不声称覆盖其他指令形式或所有默认动作语义。
