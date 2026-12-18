# 未绑定持久集合成员赋值

普通规则支持未绑定 SESSION 成员及 GLOBAL 成员赋值、一次成员名展开
（例如 `setvar:SESSION.%{TX.key}=pear`）、省略值时设置为一、删除成员以及
十进制前缀相对更新。可通过成员宏、将成员宏赋给 TX、以及字面命名
SESSION/GLOBAL 条件读取。链中的写入对下一成员可见，后续成员不匹配时仍保留。

未绑定 SESSION 使用规则集共享内存集合存储中的独立内部命名空间。
复用规则集时成员跨事务保留；独立加载的规则集相互隔离，除非宿主显式共享
集合后端。TX 仍为事务本地状态。本次不增加磁盘持久化或会话标识绑定。

这是部分兼容性，不是完整 SESSION 支持：setsid、按键 SESSION 命名空间、
SESSION 枚举/计数/正则选择、非 UTF-8 成员名以及 SecWebAppId 隔离不在本次范围内。
空目标保留现有类型化错误。相对运算按原版有符号 32 位十进制前缀转换，
无效或超范围输入转为零。算术溢出返回
`StateError::Collection(CollectionError::NumericOverflow)`，
不执行原版未定义的有符号溢出路径。存储错误通过 `Error::source` 保留结构化原因。

复现和原始观测：`verification/gaps/evidence/T-2859/run.sh`。
仅使用隔离的合成水果值及原版 v3.0.17 公共接口。
Gap 记录保持开放，等待独立复验，并保留明确未支持的范围。
