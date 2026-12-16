# VERIFY-AGGREGATE-METADATA-001

- 类别：验证故障；状态：已修复，待独立确认。
- 范围：`verification/crs_offline/actual_same_load.py` 固定客户端聚合输出解析。
- 发现：公开 PR #781 评论 7757022838；基于固定主线 `2f0eca7476c93b32e1e5df33f8033650c38621ee` 发现。
- 现象：带尾随垃圾的数字/列表前缀、无效设置值域及总组数与阶段计数不一致，可能被当作有效观测；有效字段还可能掩盖格式错误的重复字段。
- 回归：`verification/crs_offline/test_actual_same_load.py` 覆盖两种生产者格式的完整 token、重复标签、设置值域和阶段总数一致性。
- 复现：`cd verification/crs_offline && python3 -m unittest test_actual_same_load.py`；相关回归命令为 `python -m unittest test_actual_same_load.py test_same_load.py test_adapter.py test_inventory.py test_replay.py`，使用文档要求的 PyYAML 6.0.2 环境。
- 实际保留的启动观测：固定 2165 字节配置、获准的 native 与 Rust 固定客户端、仅加载；`/tmp/t1500-actual.json` 中按生产者保留观测。未执行事务，未推断来源或出处。
