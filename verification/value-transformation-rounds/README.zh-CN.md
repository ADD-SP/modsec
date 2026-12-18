# 值 multiMatch 转换轮次（T-2917）

本变更修复通用变量选择器在转换未生效时仍重复执行操作符、动作及日志的问题。
保留原始值与实际生效的转换轮次；相同值的不同物理参数仍独立处理，转换后返回
旧值仍为新轮次。不能简单按字节去重：length 和非空 parity 转换即使结果相同
也报告生效；cmdLine/compressWhitespace 只按长度变化报告生效。未报告生效的
转换输出仍传给后续转换。自定义转换的公开接口没有原版的生效标记，因此保留
每次成功调用产生一轮的既有约定；错误继续返回。

本地原版 v3.0.17 与 Rust 公开接口实际执行 156 对固定合成用例，修复前 102 对
一致，修复后 151 对一致，含原始最小反例。其余五对是既有的选定 ARGS 查询/
请求体遍历顺序差异，完整输入和双方结果保存在 residuals/，未标为兼容。
cases.tsv 明确列出进入永久回归的 151 对一致快照；运行器仍执行并报告全部
156 对。覆盖查询、表单、重复值、大小写、空/缺失、捕获、TX 累加、回调及保留
日志、五阶段返回和新事务隔离。比较器另有已知答案和故障测试。

复现：

```sh
CARGO_NET_OFFLINE=true cargo test -p modsec --lib multimatch_ --locked
CARGO_NET_OFFLINE=true cargo test -p modsec --test request_fields value_transformation_rounds --locked
python3 -m unittest discover -s verification/value-transformation-rounds -p 'test_*.py'
OUT=/tmp/t2917-new WORK=/tmp/t2917-clients bash verification/value-transformation-rounds/reproduce.sh
```

OUT 必须不存在。无网络流量、原版修改或插桩；使用继承的 Cargo 配置和锁定离线
依赖。未新增或升级依赖、公开接口或 unsafe。间接受影响的 detector/geo 对象
仍需独立 §6.4 核验。独立审查、合并后复验前 Gap 保持 OPEN。

本文不是全能力兼容、随机数量、覆盖率或验收声明；§2.2 尚未满足。特殊 scalar/
TX/count 路径、选定值源顺序、ARGS_GET 阶段 2 名称标签及全部官方/CRS 范围不在
本次声明内。完整设计、版本、证据哈希、命令和测试分项见英文 REPORT.md；原始
成对证据归档为 162112b0-1c50-43c8-a3a7-628eeb9258e4。
