# 独立计数 multiMatch 轮次（T-2863）

## 设计与范围

已经准入的独立 `&ARGS_GET` / `&ARGS_POST` 计数规则保留每次成功操作符调用、
拥有所有权的转换后输入和捕获范围。复用现有轮次调度器，在普通 TX 赋值、
回调与保留日志展开前发布捕获。否定逐次应用，不对汇总结果取反。经过变化后
返回曾出现的值仍是新轮次。大小写/trim 等不改变字节的转换不新增轮次；
`length` 总是应用，包括 `1 -> 1`，与原版 v3.0.17 一致。`t:none` 重置有效转换列表。

这是有界修复，并非完成全部 multiMatch。配对范围为内建 length、hexEncode、
hexDecode、lowercase、重置/无转换、字面量正则/数值/字符串条件、capture、
pass/log、具名/模式计数、第二阶段表单计数、普通 TX setvar 和回读。不扩大加载准入。规则链、同规则动作改变的
动态参数、自定义转换应用标志、阻断轮次停止、其他计数族和更新目标（#1381）
不在兼容性声明内。不改变公开 API、依赖或 FFI。

## 原例、缩减与关系

`original/multi.*` 原样保留公开 #1380 的
`9a5037de943a0039640f5f1d78b19945a8bd4aa3`，发现版本为主线
`76eb179f4bd72b3ab0df65c68835918d9baace9c`。计数二时原版输出 `2|2|2`、
`1|1|1`，Rust 基线只有后者。计数一时原版输出两次相同的 `1|1|1`：
轮次由转换的应用决定，不仅由字节变化决定。`original/provenance.txt` 标明已授权
公开档案。自建缩减 `inputs/reduced.conf` 通过十六进制转换与增量放大同一缺陷，
原版计数三次，Rust 一次。`before/reduced.*` 来自指派主线
`24d73d9730f3d96bb6293a319bbc9e3005220505`，`after/` 为修复输出。
两者均为良性本地合成输入，不是官方测试。

`related-tx/` 保留公开 #1379 在 `f3010efe7a4393c5fc92a095ae6f34b306f51afe`
的五组未解决夹具与观测。它们更早失败：Rust 加载拒绝 TX 计数 multiMatch，
原版接受并记录轮次。直接根因为独立准入限制与 TX 计数求值路径；此修复不改动
这两者，也不宣称解决五项差异。T2857-COUNT-MULTIMATCH-ROUNDS-001 保持 OPEN，
等待独立复验与合并，不自行关闭。历史普通非 multi 捕获指控不是此缺陷，
这里不宣称复现。

## 复现

在附录 A 镜像仓库根目录执行：

```sh
OUT=verification/count-multimatch-rounds/after verification/count-multimatch-rounds/reproduce.sh
python3 verification/count-multimatch-rounds/compare.py verification/count-multimatch-rounds/after
cargo test -p modsec --test request_count --locked --offline standalone_count_rounds
```

脚本调用已安装原版 v3.0.17 公开 API，不插桩、不发外部流量。源码包校验值、
编译器版本与继承 Cargo 配置见 `provenance.txt`。pkg-config 为 3.0.17，原版 stderr
保留运行时版本。生产 Rust 不链接 ModSecurity。客户端复制自本基线已存在的
regex-count-admission 客户端，用 Cargo compiler-artifact JSON 找到真实可执行文件，
不假定 target 路径。独立客户端沿用既有锁定依赖，workspace 锁文件未改。

确定性比较器检查加载接受、两阶段返回、无干预、回调与保留消息及顺序/logdata、
TX 回读、事务身份所有权、严重性/标签。由于原版交错输出元数据而 Rust 在保留
记录后输出，元数据分流比较。原始原因文本与偏移保留但不比较。未知记录拒绝；
已知答案变异涵盖丢失回调、捕获变化、阶段错误、事务关联和未知字段，非法正则
配对检查拒绝。这是作者证据，不是独立复验或正式随机覆盖。此最小客户端不覆盖
审计、调试与文件输出语义。

## 安全与依赖

改变的安全路径为 `modsec::evaluate::request_headers` 的 RequestCount 分支。
拥有所有权的向量传递输入和捕获范围至现有调度器，不改变指针、生命周期、析构
或 Send/Sync 契约；不新增/修改项目 unsafe 函数、块或 impl。正则执行经
`match_regex_operand` 间接使用未改变的 pcre2 / pcre2-sys FFI；须由 Safety 独立核对
间接后端范围，不能仅因修改行不含 unsafe 而排除。既有 geo/detector 项目 FFI
不因这些合成正则/数值夹具而改变。无依赖或锁变更，§6.2 新版本准入不适用。
这些检查不证明更广后端、项目安全或最终覆盖率要求。

## 当前主线集成

已集成主线 `9d01e573471eb41a2fe7445063a06630e4d5daa3`，两侧断言均保留：
`request_count` 同时注册独立轮次模块以及主线 TX 捕获、TX multiMatch 和目标更新模块。
Gap 保留主线发现记录和作者修复章节，等待独立确认前保持开放。

`after/invalid.native.out` 的行末空格属于原版原始诊断输出，故逐字节保留，
不静默规范化原始证据；这不是源代码格式，新源码仍须无多余空白。
