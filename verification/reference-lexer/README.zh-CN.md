
### 语义 Token 原型（实验性）

在隔离的可插桩源码副本中，对固定版本的生成 Parser 源码应用 fail-closed 插桩：

```sh
python3 verification/reference-lexer/apply_parser_observer.py /path/to/isolated/src/parser/seclang-parser.cc
MODSEC_LEX_OBSERVATION_FILE=/tmp/raw-matches.jsonl \
MODSEC_LEX_TOKEN_OBSERVATION_FILE=/tmp/tokens.jsonl /path/to/observer < synthetic-rule.txt
python3 verification/reference-lexer/decode_tokens.py --source synthetic-rule.txt \
  --tokens /tmp/tokens.jsonl --matches /tmp/raw-matches.jsonl \
  --output /tmp/tokens-with-byte-spans.jsonl
```

Parser 插桩在前瞻符号移动前记录 Bison Token 符号和源码范围。解码器从原始输入恢复精确字节切片（包括 UTF-8 多字节内容）。解码器会拒绝所有超出源码范围或载荷与源码不符的扫描器记录，即使该记录不会被选中。留存的合成捕获包含 65 字节配置文件之外的尾部原始范围 `[65,66)`，现会被拒绝。扫描器偏移仍为进程全局且不会在不同配置间重置；仅支持每个全新进程处理单个输入，多输入进程的跨度不可信。额外字节及重置生命周期均未解决。结构化词法诊断及 §5.1 未插桩/插桩语义透明性仍缺失。该原型仅属实验性质，不得用于正式兼容性判定。

固定版本插桩源码副本现已构建成功，上游 `make check` 为 5,123/5,123 通过；未插桩副本也独立得到相同汇总结果。构建及测试证据见 `DESIGN.md`。这仅是汇总级冒烟验证：尚未核对逐例输出一致性、Parser 可见状态，也未确认 Token 观察流，因此 §5.1 正式使用仍受阻。

现已保留一个实验性合成端到端捕获：官方 rules-check 工具加载包含 UTF-8 `café` 的本地良性规则，生成语义 Token 事件和 Flex 原始匹配。解码器按 Parser Token 结束边界选取对应扫描匹配，因此会排除前导空白及引号分隔符。捕获中超出源码的扫描器范围现会被解码器拒绝。证据 ID 以及 Bison 起始位置、扫描器尾部偏移和进程全局偏移问题均记录在 `DESIGN.md`。应用 `.ll` 插桩后须使用 Flex 重新生成 `seclang-scanner.cc`。该冒烟测试不构成 §5.1 透明性证据；结构化诊断捕获及逐例未插桩/插桩 parity 仍未完成。
