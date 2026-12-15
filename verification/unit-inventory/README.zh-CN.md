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
# 双侧终端流

`paired_report.py` 接收 discovery JSON 和分别命名的 native、Rust JSON
流。每侧声明 side、producer 和源摘要；跨文件流可逐行声明源摘要。两侧分别
复用 `project_outcomes.py` 的严格校验器，再按身份比较实际观察值/字节。原始
期望、各自产生器断言和实际值分开保留；两侧断言失败不代表实际值相同。缺失
兄弟项、重复身份、孤立项和无效证明均不能算作成功比较。捕获仍不支持；native
非捕获输出由 #517 负责。

```sh
python3 verification/unit-inventory/paired_report.py discovery.json native.json rust.json -o paired.json
```

既有清单证据仅证明源发现；既有项目结果仅校验单侧 Rust 流，不证明两侧对照。
本功能不声称已回放语料。

## 合成 native producer 冒烟测试（有限增量）

运行 `python3 verification/unit-inventory/unit_smoke.py --output /tmp/native.jsonl`：生成两个内容相同的合成果测试文件（路径不同但 basename 和 ordinal 相同），通过 `extract.py` 按真实字节发现，调用已安装的公开 reference runner，并输出逐用例实测 JSONL。脚本不会遍历官方测试夹具目录。本增量尚未编排 Rust producer 或 paired report；不得将其视为配对证据。
