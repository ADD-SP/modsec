# 工厂命令分派修复（T2769）

## 设计与范围

验证命令 `factory-transform-<name>\t<input-hex>` 改用 `strip_prefix`
移除完整字面前缀，将原样名称交给已有验证专用工厂模型。不改变大小写、别名、
工厂映射或规则准入。旧数字偏移为 17 而非 18，留下 `-`，使所有名称落入通用
恒等绑定。这是验证工具故障，不是引擎语义差异。

永久端到端测试运行真实 Rust 流客户端，采用普通 ASCII。小写、大写、trim、
hexEncode、length 非恒等控制避免恒等实现误通过；另外覆盖恒等、空输入/名称、
大小写敏感名称、工厂前缀名称、错误十六进制/字段数、带标识输出及未受影响的
直接组件路径。

## 复现与证据

基线为 `58df8578be9d04e5203055ee8bf0db462bc88a54`。
`evidence/T2769/inputs.tsv`、`before.stdout` 保存五项原始 ASCII 输入和 Rust
原始输出。基线运行：

```sh
cargo run --locked --offline -q -p modsec-unit-replay < verification/unit-replay/evidence/T2769/inputs.tsv
```

输入文件由本任务新增，检出基线时须恢复这些公开字节。四个非恒等控制错误返回
输入，第五个为刻意设置的恒等控制。修复后运行：

```sh
cargo test --locked --offline -p modsec-unit-replay
python3 verification/unit-replay/reproduce_factory_dispatch.py /tmp/factory-dispatch
```

第二条命令在两个真实客户端执行十二项合成控制，各自核对已知答案，保存精确输入、
原始标准输出/错误/退出码、argv、源码及锁文件哈希、提交和白名单构建设置。
原生客户端是仓库中的 `verification/unit-inventory/reference_runner.cpp`，
通过真实事务调用未修改 v3.0.17 的 `Transformation::instantiate("t:" + name)`
和 `transform`。不修改官方数据或预期，不使用流量、插桩或钩子；结论仅限命令分派
及输出字节，不代表完整规则或事务兼容。

## 历史证据处理

错误命令引入于 `82c20f99b55730f0b5eba0238e83aacaf9164ffe`。
自该提交至本修复期间所有经 `factory-transform-*` 得到的观测，均不能证明指定
转换实际运行，即使恒等输出恰好正确。初始失败探索控制仅保留作工具故障复现，
不计兼容证据。本任务仅重跑工厂分派控制。

通过 `git grep 'factory-transform-'` 及命令/结果历史核查，未找到仓库中调用该
路径的生产者。`replay_transformations.py` 发送 `transform-*`。
`results/transformations.jsonl` 缺少经过认证的工厂命令原始回执，不能升级为工厂
执行证据；本任务不重跑或改写其旧断言。`FACTORY-BINDING.md` 也只是源码清单。

T2759 PR #1320 的 `bd7f3d3cb4a702867d26c0222c97e5914329929e` 使用直接
`transform-*`：六项合成控制与十七项已执行原始用例不受影响，364 项待验仍待验。
对应 artifact 为 `84973a49-83a8-4031-9a28-bbebede2837d` 和
`718ad260-879a-49d8-9424-5c9c926fed02`。T2761 PR #1322 负责操作符路径，
本修复不改变该分支。两任务未执行项不在此计通过。当前检出无法核查未定位或私有
历史执行，取得可认证回执之前仍待验。

## 安全与限制

只修改安全字符串分派、验证客户端和测试。引擎、公共 API、依赖、锁文件、FFI
实现、unsafe 块/函数/impl、资源契约和并发不变量均无直接或间接变化。转换实现及
原生参考调用保持不变，未识别新增 §6.4 对象。完整官方/CRS 重跑和随机活动均未执行，
仍待验。§2.2 尚未满足。Gap 保持开放，等待修复集成版本的独立复验。
