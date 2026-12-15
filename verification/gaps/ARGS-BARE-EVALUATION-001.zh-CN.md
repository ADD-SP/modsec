# 裸查询求值顺序与最终元数据：ARGS-BARE-EVALUATION-001

- **类别/状态：** 可观察的求值语义差异 / 本地已修正；待独立确认。
- **范围：** 裸 `ARGS_GET` 规则候选求值；一条普通 `pass,log` 规则将各 `%{MATCHED_VAR}` 追加至 `TX.trace`，第二条普通规则观察该 trace，并检查保留的 `msg`/`logdata`。不涉及宿主读取/读取回显、存储、规则链、带键选择器或参数化选择器。
- **参照：** 使用仓库中未经修改的 ModSecurity v3.0.17 实测证据 `verification/evidence/T1179/`（源码 SHA 和环境见 `environment.txt`，原始输出 `bare.raw`，公开 API 可执行复现为 `client.cpp` 与 `reproduce.sh`）。夹具含 pass/log TX trace、第二条 trace 观察规则、保留的 message/logdata、重复与交错键、交换值、不同名称交换、单值与缺失控制，以及重复新事务后再测缺失输入。这是本地原版实测，不是从读取回显推断。
- **原始反例：** `fruit=pear&berry=lime&fruit=plum`。原版裸求值 trace 为 `|pear|plum|lime`，最终直接元数据为 `berry=lime`；修复前 Rust 按源输入顺序遍历，trace 以 `lime` 结束，最终候选元数据不符。
- **最小区分用例：** `/fruit?fruit=pear&fruit=plum` 的原版 trace 为 `|pear|plum`；交换后 `/fruit?fruit=plum&fruit=pear` 为 `|plum|pear`。不同名称控制 `apple=pear&berry=plum` 及其交换保留实测输入顺序。缺失控制 `/fruit` 不产生 trace 或直接消息。结论仅限仓库记录的这些夹具。
- **修复/回归：** 求值器将裸 `ARGS_GET` 候选按名称首次出现顺序稳定分组，组内保序；同时更新此裸选择器最后一个成功候选的归属，使 `MATCHED_VAR_NAME`、message、logdata 均指向最后候选。该投影仅用于求值，不改请求存储或宿主读取。永久 Rust 同夹具语义矩阵为 `crates/modsec/tests/standalone_argument_candidate_setvar.rs::bare_query_evaluation_groups_repeated_keys_and_retains_final_metadata`，涵盖每个独立事务、重复键和交换控制、不同标签、缺失输入、TX trace 及两类保留元数据。
- **复现：** 原版 `cd verification/evidence/T1179 && bash reproduce.sh`；Rust `cargo test -p modsec --test standalone_argument_candidate_setvar`。原版原始输出保留于 `bare.raw`；Rust 回归输出由命令生成。修复前对照以原版序列及此前 Rust 源顺序求值差异为依据；不声称覆盖更广容器或键分布。
- **边界：** 不推断 GET+POST、ARGS 合并、POST 参数、正则选择器、排除项、任意哈希迭代、规则链行为或通用容器顺序。带键候选语义属于独立 T-1205；相邻动作调度属于 T-1169，本次保留。
- **独立确认：** 待进行。

见[英文文档](../../query-collection-order.md)和[中文说明](../../query-collection-order.zh-CN.md)。
