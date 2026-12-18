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
报告始终以已发现的声明用例为分母，即使任一完整流缺失或被拒绝也不例外。新增
的 `accounting` 字段报告用例分母、一一对应的 `declared_case_ledger`（完整类别/路径/序号/
摘要身份、发现与配对处置，以及按侧匹配的观测；不可用时保留为空）、唯一身份、重复声明用例行、来源用例处置、
已配对/不可用/歧义/缺少对应项计数及未匹配记录。失败的发现来源仍显示为未解决来源；
意外 producer 记录仍列为未匹配。完整清单不意味着配对完整。

可选的被动上游注册收据使用 `--registration receipt.json` 提供，与源声明及
实测观察分离。仅当完整来源信息（归档、harness/binary 身份、feature flags、
调用参数及发现状态）一致，且每个声明位置均有精确路径/SHA-256/原始序号条目，
无重复或孤立项、聚合计数一致时才接受。必须明确枚举已注册和未注册位置。缺失、
部分或不匹配证据会使所有注册状态保持 `unknown`，绝不会把缺少观察推断为注册。
收据仅为元数据，不执行任何程序；现有调用无需改动。4,336 个源位置与历史
4,329 总数的差异仍未解决，不声称存在七项遗漏。

```sh
python3 verification/unit-inventory/paired_report.py discovery.json native.json rust.json --registration receipt.json -o paired.json
```

既有清单证据仅证明源发现；既有项目结果仅校验单侧 Rust 流，不证明两侧对照。
本功能不声称已回放语料。

## 合成 native producer 冒烟测试（有限增量）

运行 `python3 verification/unit-inventory/run_paired_smoke.py` 执行有限配对 KAT。它创建两个普通合成果测文件（均名为 `fruit.json`，但路径不同），经 `extract.py` 发现，再对同一批字节运行 native smoke 和真实 Rust 公共 `StringOperator::Contains` producer，并将实测流交给既有 `project_outcomes` 与 `paired_report`。断言双方各四条来源绑定记录、两路径各含 ordinal 0/1，且实际值相等。不读取官方语料，复用既有报告与单元测试入口。

KAT 局限：`fruit_kat.py` 在少量合成 UTF-8 输入上覆盖 `contains`、`streq` 和 `noMatch`。`test_paired_transforms.py` 包含聚焦实测路径 KAT `test_measured_fixed_fruit_rows_bind_source_occurrence_and_wire_output`：它通过 `paired_report()` 运行实际固定 Rust lowercase/none 水果生产器，覆盖结果相同的重复位置，并检查脱离原始线输出的结果、仅修改 source_case、以及预期值不匹配时不把断言提升为实测值。可运行 `python3 -m unittest verification.unit-inventory.test_paired_transforms.PairedTransformTests.test_measured_fixed_fruit_rows_bind_source_occurrence_and_wire_output`，或模块 `python3 -m unittest verification.unit-inventory.test_paired_transforms`。仅使用已审阅的固定合成水果 smoke，不读取官方夹具，不声称官方套件或兼容性证据。`test_project_outcomes.py` 覆盖缺失、空、有效、无效及相互矛盾的预期字节 attestations：源预期本身不可断言时保留测量字节；producer attestation 错误时仍单独保留原始测量字节与基于来源预期的测量比较，但将该行标为 unreliable。缺失测量及 adapter 错误仍不可用。这些是工具契约 KAT，不代表完整引擎、上游语料或广泛兼容性证据。


配对果实冒烟测试可用 `python3 verification/unit-inventory/run_paired_smoke.py --output-dir /tmp/fruit-run` 执行。输出目录保存原始合成夹具、发现清单、native/Rust 原始进程观测、规范化 producer streams 和配对报告。原始 stdout/stderr 由原始进程字节进行 Base64 编码，因此无效 UTF-8 也可精确往返；用于 framing 的解码文本不会替代原始证据。此证据仅涵盖本地合成的 `contains` 输入，不代表上游语料、其他操作符、转换或完整引擎兼容性。

旧版 replay 身份：紧凑历史输入保留其版本化的 source/category/ordinal 身份；投影输入可显式携带从零开始的原始文件序号。使用快照形式时，须同时提供原始捕获字节、SHA-256 和投影。Replay 验证摘要并逐项核对投影用例在原始位置上的内容；遇到重复、无效、不匹配或未认证的位置会明确报错，不会重新编号。同一快照支持多个位置。
# 旧版配对 smoke 传输说明

`run_paired_smoke.py` 使用现有原生四列 UNIT 响应（请求 ID、回显输入十六进制、判定、负载）。构造测量行前校验顺序身份、摘要、请求回显、精确字段数及空操作符负载。无效传输记录为适配器故障；只有有效但不相等的观测才是行为差异。本次有限修复不改 `fruit_operator_batch.py`、生产者或 #643。
`test_paired_transforms.py` 使用显式内存 lowercase feeder 调用 `replay_entry`，随后不改写来源证据地把结果传给 `paired_report.report`。由于声明的夹具没有可读取来源，replay 返回 `source_sha256=None`，报告必须拒绝将其作为可比较记录；不伪造另一侧 producer。上述固定水果 producer KAT 另行端到端验证经认证的实测输出路径。运行 `python3 -m unittest verification/unit-inventory/test_paired_transforms.py verification/unit-inventory/test_paired_report.py`。不使用子进程或外部夹具。

## 保留投影快照

`project_outcomes.project` 和 `paired_report.report` 返回递归分离的元数据快照。构造完成后调用方修改嵌套来源/预期记录、生产者行或回执容器，不会改写保留的原始声明；顺序和各次出现序号仍彼此独立。合成水果标签测试覆盖未修改控制、显式与缺失预期，以及构造后的修改。本修复仅处理报告边界的别名问题；不改变生产者证据，不把预期转换为观测，也不验证未测数据。

## 固定版本逐次核对

见 [RECONCILIATION.zh-CN.md](RECONCILIATION.zh-CN.md)：T-2844 重新运行及逐次实际值/断言账本。
官方 harness 注册分母仍未知，历史剩余数量不能作为当前证据。
