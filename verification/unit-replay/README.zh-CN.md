# Rust 单元夹具回放

此测试专用工作区程序通过 `modsec::operators` 公共字节及数值操作符 API 执行
测试。`replay.py` 将跟踪的 v3.0.17 全部 operator 清单逐行或批量送入适配器，
并将对齐结果写入 `results/operators.jsonl`。每条记录保留清单 ID（类别/源文件/
序号）、原始输入、参数、原始预期、实际观察、断言结果及适配器错误。明确记录
不支持及无效数据；没有观察值的记录不会被算作通过，也不声称其行为兼容。

复现命令：

```sh
python3 verification/unit-replay/replay.py --mode batch \
  --output verification/unit-replay/results/operators.jsonl
python3 verification/unit-replay/replay.py --mode stream \
  --output /tmp/operators-stream.jsonl
```

输入协议为 `operator<TAB>input-hex<TAB>parameter-hex`。Rust 不接收预期值，不能
用预期伪造观察结果；原始清单 `../unit-inventory` 不作修改。本工具不声称运行了
上游 C++ 测试。超出已实现接口的操作符会逐条标记不支持。
