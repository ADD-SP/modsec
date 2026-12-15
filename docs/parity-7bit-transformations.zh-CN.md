# 七位奇偶校验转换

内置转换 `t:parityEven7bit`、`t:parityOdd7bit` 和 `t:parityZero7bit` 在通常有序的字节转换管线中执行。偶/奇校验转换保留低七位，并按需设置第 7 位以分别形成偶/奇校验；零校验转换则清除第 7 位。它们保持字节长度并保留非 UTF-8 数据。输入未改变时继续借用；改变时才分配输出。`t:none` 与规则转换列表中的其他转换一样重置这些转换。

名称和字节行为已根据提供的未修改 ModSecurity v3.0.17 源码（`src/actions/transformations/parity_*_7bit.*` 及其转换测试夹具）核对。
