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

## 线协议修复后续（T-104）

因审查意见 #113 / 6335963935 指出流式调用端 `.strip()` 会在校验前删除多余记录
及空白，先前 #113 的回放观察已作废。现两种模式均读取原始字节，并要求精确的
LF 终止记录：流式模式必须恰有一条输出记录；批量模式每个请求必须恰有一条记录。
CRLF、缺少 LF、额外空白/数据记录及数量不匹配均不能产生布尔观察。仅已知适配器
错误（含 `not_supported_operator`）保留原分类；未知或被空白改变的记录标记为
`malformed_adapter_output`。

干净重跑（上述流式命令及对应 `--mode batch`）两种模式各得到 3,955 行：98 条观察/
断言通过、3,857 条不支持，断言失败、无效数据及缺失结果均为零。两份 JSONL 按字节
一致（SHA-256：`fe356b6c513b73a2f037b497b2a2eaeef2f566f9a2bb1216f660c0e70db1ed16`）。
原始输出作为工件保留：`c0adfd47-84a2-49dd-a96b-003e7cb37573`（流式）及
`f73a8054-47c8-4495-b30c-e52bd90b080a`（批量）。旧流式/批量观察已被取代，不再作为
兼容性证据。不对不支持用例声称兼容，仍待独立确认。


## 验证操作符扩展（T-122）

当前支持集合新增 `validateByteRange`、`validateUrlEncoding` 和
`validateUtf8Encoding`，直接回放未修改的官方清单。此前分布为 3,955 条，
98 条有观察、3,857 条不支持。本次覆盖 54 条官方验证用例（8+14+32）；
其余不支持数为 3,803，实际得到 149 条布尔观察及 3 条普通无效参数结果。字节范围参数编译
错误作为普通分类错误保留，不误标为不支持或引擎差异。字节输入使用十六进制
线协议，不作文本转义。

已跟踪的 `results/operators.jsonl` 是当前批量回放结果，共 3,955 行（152 条已支持、
3,803 条不支持；149 条观察、144 条断言通过、5 条断言不符、3 条无效参数错误）。
五条不符为 UTF-8 原始夹具 #27–#31；原始 ID、字面源输入、预期值及观察结果见
[`VERIF-UTF8-FIXTURE-001`](../gaps/VERIF-UTF8-FIXTURE-001.md)。这仅表示夹具断言不符；
尚未与原生参考实现对照，不能据此认定引擎存在差异。上文 98 条及对应摘要为已被取代的
T-104 旧结果，并非当前结果。


### IP 匹配优先级后续

扩展前检查了不支持用例分布：`ipMatch` 是最大且存在公开 API 的家族（3,623 条）。
适配器现将原始官方字符串输入和参数交给 `IpMatch::parse` 与 `IpMatch::evaluate`；
非字符串输入另行分类，解析失败保留为 `invalid_ipmatch_parameter`。本次增加
新增 3,623 条受支持的 ipMatch 行，其中 3,622 条产生布尔观察，另有一条因畸形参数产生适配错误。
总支持数由 152 增至 3,775，包含 3,771 条布尔观察、3,766 条符合夹具断言及五条不符；仍有 180 条不支持。
这只是夹具比较，不代表与官方引擎兼容。适配器测试包含 IPv4/IPv6 正反例及畸形参数。
