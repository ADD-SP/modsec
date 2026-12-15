# ModSecurity 3.0.17 单元夹具发现清单

`cases.jsonl` 和 `sources.json` 保持既有消费者格式。新增的 `discovery.json`
按根目录、文件和用例记录结构化发现结果：相对路径、SHA-256、显式源修订标识、
从零开始的序号、原始 JSON 值/类型，以及分类后的读取、解析和结构失败。损坏
字节以 Base64 保留。单个坏文件或坏用例不会丢弃其兄弟项；无法枚举根目录与
未解决的用例分母会明确记录，并区别于真正的空数组。未提供源修订时字段为 null。
本清单不宣称覆盖上游全部内容。

```sh
python3 verification/unit-inventory/extract.py ROOT --output OUT --source-revision REV
python3 -m unittest verification/unit-inventory/test_extract.py
```

仅用于 JSON 清单提取和夹具发现，不运行规则引擎或解析 CRS。
