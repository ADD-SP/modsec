# 对已存本地观测评估 CRS 原始谓词

`original_predicates.py` 只读取惰性证据，不启动记录中的命令、客户端、
钩子、HTTP 服务或目标工具，不修改官方夹具、预期、源码、配置或结果。
本次使用已合入的 #1319/#1329/#1344 接口，不修改生产引擎。

## 范围与设计

源码读取器使用已固定的纯 Python ruamel.yaml 0.18.6，重新解析原始 YAML
字节。`wire_adapter.bind` 按路径、哈希、测试及阶段序号独立关联完整的本地
宿主输入，并保留所有原始预期节点。整个测试原子处理，顺序取自源码。
评分器要求存档执行的输入文档、MEX1 字节、源码到执行的映射、不变的加载
快照、进程正常结束、完整有序阶段、互不混淆的事务标识及 TX/END 边界一致。
回调字段还须与其原始内容及当前事务一致。缺失、重复、乱序、截断或冲突的
证据使两端均保持待定，不按规则 ID 重新分配记录。没有绑定的原始阶段仍会
列出，绝不静默跳过。这些是完整性与关联检查，**不是输入证据的真实性认证**。

`evaluate(present, original, log_ids=None, host_status=None)` 分别返回每条
原始谓词的结果，包括待定项。规范整型 `expect_id`、单项 `expect_ids`、
`no_expect_id` 及非空 `no_expect_ids` 检查完整指定通道内的存在或缺失。
证据保留重复项与顺序。空、缺失及 null 预期不是通过；通道未观测与已观测
为空不同。规范整型 HTTP 状态预期只与实际观测的宿主 HTTP 结果比较。
列表、字符串、布尔值及非规范数字保持待定。失败项不会掩盖待定的兄弟项；
此时整个阶段待定，不能标为完整通过或失败。

固定的 `/opt/crs-reference` 配置提供 go-ftw 2.3.0 源码
（`profile.json` 固定归档 SHA-256：
`e5f94d980cd6d75e1f9ba07b6bc81126f4725b92ee37ef94c80877fdd3bbdd98`）。
`runner/check_logs.go` 的 SHA-256 为
`8a84893640cd974f03e971787740733b61674c31da0918ad5677f2535d42938d`，测试文件
SHA-256 为 `6179b8e60bffa56910a427362b62e681943fe9890c1a39db338e4bd5daa69614`
（对照 `/opt/crs-reference/SHA256SUMS`）。实现对 `expect_ids` 使用
`ContainsAllIds`，对 `no_expect_ids` 使用 `ContainsAnyId`；固定版本测试覆盖多 ID
及缺失成员。因此非空正向列表采用全部成员语义，而非逐项独立断言。正则/文本
匹配器及其他不支持的预期族仍保持待定。固定源码证据解决此前组合语义待定项，
但不解决其他观测与报告限制。

## 真实通道边界

存档执行桥接只对**公开日志投递回调 ID**评分，不将保留消息当作回调，
不将回调当作完整错误或审计日志，不将干预状态当作宿主状态，也不将输入
响应当作已观测的 HTTP 结果。因此每份报告的**官方断言及兼容性始终待定**，
与条件性回调评分分开。回调比较保留顺序和重复项，也与两端各自的预期评分
分开。这不满足 §2.2，也不关闭引擎兼容性 Gap。原生加载读取回执、官方
连接器与终止行为、错误日志标记关联、宿主默认值及 reflect 行为、跨未执行
测试的持久状态、审计日志等价性与不支持的源语义仍待定。

## 无客户端执行的复现

使用 Python 3.13+ 和现有 `../crs-source-reader/requirements.lock`。
唯一验证依赖仍是纯解析器 wheel，SHA-256：
`57b53ba33def16c4f3d807c0ccbc00f8a6081827e81ba2491691b76882d0c636`。
从本地 wheel 源使用 `--no-index --no-deps --require-hashes` 离线安装；
不引入新依赖或锁文件变化。

```sh
python -m unittest discover -s verification/crs_offline -p test_original_predicates.py -v
python verification/crs_offline/original_predicates.py \
  /path/to/stored/source.yaml /path/to/stored/bindings.json \
  /path/to/stored/execution/report.json \
  --source-path REQUEST-911-METHOD-ENFORCEMENT/911100.yaml > scores.json
```

只读取已授权的本地存档路径。报告只是原始证据，不执行其中的 argv。
拒绝 JSON 重复键。当前单源接口有意拒绝更大执行批次中的无关记录，不挑选
方便的子集，也不绕过顺序。CrsHost 扩展的语料批次需要明确的完整批次桥接。

已知答案测试覆盖正负成员关系、重复项、空或缺失通道、状态正常/边界/错误、
失败与待定混合、完整有序的双阶段本地事务及原始内容关联。故障控制覆盖
篡改输入/传输/哈希、缺失或失败的生产者、乱序/缺失/混淆阶段、错误事务或
原始回调、阶段错误、未知或截断记录、重复 JSON 键。合成控制不冒充官方
原始实测结果。

对 #1344 普通请求存档的实际评分见
`../gaps/CRS-ORIGINAL-PREDICATES-001.md`。请一起保留输入存档和新评分结果；
其输入的被测版本与本次评分器版本不同。
