# Rust 单元夹具回放（增量实现）

此仅测试工作区二进制通过 `modsec::operators` 公共字节操作符 API 执行输入，
stdin 使用十六进制字节字段。不修改引擎，也不声称已运行上游测试。当前切片
明确将 `rx` 标记为不支持；正则须通过公开规则 API 验证。

输入行为 `operator<TAB>input-hex<TAB>parameter-hex`，输出为
`observed<TAB>0|1` 或分类后的适配器/不支持结果。Rust 不接收预期值，绝不以预期值
伪造实际结果。使用 `cargo run --locked -p modsec-unit-replay` 构建。
`../unit-inventory` 中原始清单保持不变。
