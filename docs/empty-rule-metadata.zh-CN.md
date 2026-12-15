# 空规则元数据兼容性

v3.0.17 参考实现会在加载规则时拒绝显式为空的 `@streq` 参数及显式空值 `logdata:''`。非空值和省略 `logdata` 仍然有效。Rust 加载器保留这些区别，并对上述形式返回加载错误，而非接受它们。

合成规则的原生测量结果及范围限制见 [RULE-EMPTY-LOGDATA-001](../verification/gaps/RULE-EMPTY-LOGDATA-001.md)。
