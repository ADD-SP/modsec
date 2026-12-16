# CRS-RETAINED-BYTES-001：遗漏原生保留消息字节

- 类别/状态：验证工具遗漏；本次已处理，仅有合成 KAT。
- 范围：`verification/crs_offline/producer_conversion.py` 当前原生 transcript 转换。
- 发现版本：任务起始版本 `7cf513779aa0f69e68bce2c905dc38de915cdd48`。
- 现象：RETAIN 记录携带消息十六进制字节、事务身份、规则 ID 和阶段，但转换结果只暴露 ID 投影，消费者无法检查提供的保留消息字节。
- 修改：转换现按序暴露 `stored_messages`，保留 `actual_ordered_ids` 及其仅按 ID 判断的行为。回调日志仍为独立字段。此验证的是记录格式/关联，不证明来源真实性，也不推断回调与存储消息等价。
- 证据：`PYTHONPATH=verification/crs_offline python -m unittest test_producer_conversion`（合成 fruit 标签单元测试；未执行夹具、语料或 producer）。
- 限制：未使用真实 native transcript 或夹具；不声称引擎兼容。此处未确认 Rust 源码细节，也未确认消息字节是否可能不可用。

### T-1850 过宽发现运行的失败（未解决）

- 类别/状态：验证故障；已知观测范围，原因未知且未解决。
- 测试版本：`14059cf44c1c15217150f7841041735acead7c43`。
- 记录的命令/环境：`PYTHONPATH=verification/crs_offline /tmp/t1850-venv/bin/python -m unittest discover -s verification/crs_offline -p 'test_*.py'`；临时 venv 使用已固定的 PyYAML 6.0.2 二进制 wheel，并以 `--no-deps` 安装。未保存更完整的环境详情、traceback 或错误类别。
- 披露的三个失败：`test_engine_stage_kat.StageKatTests.test_real_rust_producer_to_paired_report`；`test_native_runner.NativeRunnerTests.test_replay_to_paired_report_producer_mutation_kats`；`test_static_file_profile_pair.StaticProfilePairTests.test_actual_producers_observe_same_immutable_profile_and_fixture`。
- 该发现运行共运行 148 项（跳过 1 项），其中上述三项失败。该命令超出本任务范围；这些失败不是保留字节 KAT 结果，不计入套件成绩。已有静态检查表明测试体涉及本专项 KAT 范围之外的 producer/runner 和 paired-report 路径，但不能确定失败原因。运行时原因、究竟是环境还是行为问题均未知。本次没有保存 traceback，也不重建 traceback。受限的后续工作未重跑该命令或测试。
- 不将这些失败标记为运行时无关、通过或已解决。作为未解决的验证问题保留，待适当范围诊断。
