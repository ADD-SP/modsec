# T2524-SINGULAR-001：单数续接目标的标识

来源为 PR #1194 评论 7818423044。作者在指定版本
`f23f5629d24da2a282ec54f8665e2473288406a8` 上用公开接口复现。
`rust-before.out` 保存修复前失败回归；`native.out`、`rust-after.out`
保存原版 v3.0.17 与修复后结果，未归一化标识。`environment.out`
保存版本、动态库解析、继承的编译参数、发布包摘要，以及 1,449 个与
发布包逐字节相同的 C/C++ 源码/头文件记录。未修改或插桩官方实现。

根因：单数目标沿用上一成功候选的值，也错误沿用了其名称。原版则以
`MATCHED_VAR` 或 `MATCHED_VAR_NAME` 作为当前目标标识；NAME 的值仍为上一
名称。修复仅更改单数目标公共选择分支的标识，不特殊处理键名；不改变
操作符、转换、动作调度或复数标识逻辑。

在仓库根目录执行：

```sh
bash verification/gaps/T2524-SINGULAR-001/run.sh
cargo test -p modsec --test chained_rules --locked
cargo test -p modsec --test message_logging --locked
```

16 个普通查询/请求头配置覆盖两种单数目标、续接命中/失败、可区分新标识
的下一 NAME 条件，以及无链独立规则对照。每个规则集复用于命中、其他值、
缺失、空值及再次命中，共 80 个事务。邻近查询/请求头带普通匹配值，区分
正确的按键选择与误选邻居。对照检查 240 个 TX 字段及 240 个有序的阶段
1/2/5 后续日志数据字段，并检查原版加载、阶段返回与无干预。Rust 断言
阶段结果、消息 ID、消息标签及数据。无链对照不生成单数上下文。原公开
查询缩减对应 query-matched_var-basic，并增加值及阶段见证。未用官方输入。

去重：沿用公开编号 T2524-SINGULAR-001，由 T-2526 处理。
MATCHED-VAR-CHAIN-LATEST-001 关注推进到下一实际集合候选，
MATCHED-VAR-NAME-TARGET-001 关注将前一名称作为目标值；均未记录当前目标
动作可读标识。T2483-001/#1194 的复数标识由既有永久回归保护。
#1191 为斜线选择的链首，不是本任务的按键链首加单数续接；不宣称修复它。

未变更依赖、unsafe 代码或契约。§6.4 间接受影响对象须独立核验：
`header_bridge::ffi::header_indices`，及
`detector::modsec_detect_sqli`/`detect_sqli`、
`detector::modsec_detect_xss`/`detect_xss`（后续名称目标可收到不同字节）。
功能测试不能代替专职 Safety 证据；无新增或修改 unsafe impl；不宣称原生
Miri 覆盖。

范围仅为离线普通合成 pass/log 公开 API 对照；不覆盖响应、持久集合、
审计、安全行为、官方全集、随机数量或完整兼容性。Gap 状态为已修复待独立复验。
