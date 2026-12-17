# T-2062：普通标签观测投影

- 类别：验证工具证据/投影差距
- 状态：本地已处理；不声称已独立验证
- 范围：仅限提供数据的内存普通固定 fruit-label KAT 记录
- 发现依据：#1004 / T2038 公开观测（#7791027891），提交 `9a5ce761285a5c3aaa784096008d2a3de7e8cc4e`
- 证据：`verification/reference-regression/ordinary-labels/test_named_pair.py`

类型化普通 `ClientObservation` 保留实际测得的消息文本、日志数据文本及有序标签，但此前 `stage_record` 未输出这些字段。现在仅对实际观测到的 POST KAT 投影这些字段；同级 GET 阶段维持原有范围。普通报告投影比较 message、logdata 和 tags，并保留空字符串及重复标签顺序。源字段属于实际观测，不是预期声明。必须使用显式绑定；缺失的引擎阶段或配对语义仍不可用。合成测试覆盖相同、变化、空值、重复项及同级隔离。本工作不构成引擎、套件或阶段兼容性证明。
