
### 语义 Token 原型（实验性）

在隔离的可插桩源码副本中，对固定版本的生成 Parser 源码应用 fail-closed 插桩：

```sh
python3 verification/reference-lexer/apply_parser_observer.py /path/to/isolated/src/parser/seclang-parser.cc
MODSEC_LEX_TOKEN_OBSERVATION_FILE=/tmp/tokens.jsonl /path/to/observer < synthetic-rule.txt
python3 verification/reference-lexer/decode_tokens.py --source synthetic-rule.txt \
  --tokens /tmp/tokens.jsonl --output /tmp/tokens-with-byte-spans.jsonl
```

Parser 插桩在前瞻符号移动前记录 Bison Token 符号和源码范围。解码器从原始输入恢复精确字节切片（包括 UTF-8 多字节内容）。当前原型尚未与 Flex 原始匹配记录关联，也未输出结构化词法诊断，且尚未通过真实观察器构建或 §5.1 未插桩/插桩语义一致性检查。它仅属实验性质，不得用于正式兼容性判定。
