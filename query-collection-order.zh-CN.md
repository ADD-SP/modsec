# 查询集合的读取顺序

处理请求头后，`Transaction::readback(b"ARGS_GET")` 会按参数名分组查询参数：同名成员保持其原有组内顺序，各组按该名称首次出现的顺序排列。这只是宿主可观察的读取投影，不会重排已存储的请求输入。`ARGS_GET:fruit` 等带名称选择器仍是独立操作。

此行为依据范围明确的 v3.0.17 对照，详见[差距记录 ARGS-BARE-GROUPING-001](verification/gaps/ARGS-BARE-GROUPING-001.md)。本文不声称所有 ModSecurity 集合或内部存储都具有通用顺序。

## 裸查询规则求值

对于裸 `ARGS_GET` 规则目标，v3.0.17 会从参数名首次出现的位置开始，将重复名称分组求值，并保留组内顺序。因此 `fruit=pear&berry=lime&fruit=plum` 的求值顺序为 `pear,plum,lime`；交换两个 fruit 值后为 `plum,pear,lime`。本次实测中，只出现一次的不同名称仍按输入顺序排列。最终保留的 `MATCHED_VAR_NAME`、消息和 logdata 指向最后一个成功候选（第一个例子中为 `berry`）。此结论仅针对测量的求值行为，不涉及宿主读取、存储、其他容器或带键选择器。

可在 [T1179 证据](verification/evidence/T1179/README.md) 中复现并查看 v3.0.17 原始输出（`bare.conf`、`uris.txt`、`reproduce.sh`、`bare.raw`）。永久 Rust 回归在 `crates/modsec/tests/ordinary_macro_setvars/standalone_argument_candidate_setvar.rs` 使用相同合成 URI 和配置语义；运行 `cargo test -p modsec --test ordinary_macro_setvars standalone_argument_candidate_setvar::`。
