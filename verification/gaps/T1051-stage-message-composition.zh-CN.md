# T1051 — supplied-stage 消息字段与组合限制

- **类别/状态：** verification projection 正确性；PR #994 的合成数据修正。
- **发现：** Rust stage 行中显式提供的 outcome、host effect、message count、message、logdata、tags 和 messages 经普通适配器保留。嵌套消息必须具有已识别且类型正确的字段；畸形值无效。列表顺序及重复项保留，不去重。缺失值仍不可用。
- **限制：** native stage 转换不能证明等价消息语义；配对消息通道不可用，不报告相等/不同。手写夹具不能认证 producer 映射。未运行 producer、engine、corpus、replay 或真实 suite。
- **证据：** 手写内存 fruit/pass/log 行经两个 batch adapter 和 `project_pair` 组合，覆盖重复、缺失、畸形和不同值。定向测试命令：`python3 -m unittest verification/reference-regression/test_stage_projection.py`。

## 后续：嵌套形状对称验证（T-2038）

供给数据回归报告：Rust 侧 `tags=[7]` 与 `messages=[{"message": 7}]` 被计为 `different`，而相同畸形 native 值会被拒绝。原报告示例中，对侧有效 tags 为 `['pear','pear','plum']`，Rust 畸形值导致 measured count 为 9，而 native 畸形侧为 8。这是投影契约不对称，不是 producer 证据。

`project_pair` 现在对两侧分别验证列表元素及嵌套消息（精确字符串类型检查亦拒绝布尔值作为数字）；无效值不计入 measured field count。验证按字段独立执行，有效兄弟字段仍可计数。测试通过实际投影结果调用 `assemble_summary`。既有 missing/unavailable 行为和 ordinal 绑定不变。普通 `ClientObservation.stage_record` 对省略元数据的限制不同，仍明确保留。

范围仅限合成、内存、手写 fruit-label observations。未运行 producer、policy、corpus、fixture search、batch runner、engine、suite、hooks、instrumentation、traffic、安全测试或漏洞工作；不推断 producer 含义或 phase 等价。这是关键工具 KAT，不作更广正确性声明。
