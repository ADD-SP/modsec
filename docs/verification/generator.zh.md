# Oracle-beta 规则生成器

`tools/oracle_beta/generator.py` 是一个无第三方依赖、带固定种子的 JSONL 生成器，覆盖一小部分有文档说明的 SecLang。它输出 `SecRule`、配套的本地合成事务及特征标签，不会发送网络流量。运行方式：

```sh
python3 tools/oracle_beta/generator.py --seed 42 --count 100 --format jsonl
python3 tools/oracle_beta/generator.py --seed 42 --count 10 --format rules
python3 -m unittest discover -s tests/oracle_beta
```

当前子集组合有限的请求目标、操作符和转换函数，并使用 phase 1 `pass,nolog` 动作。每个目标都与匹配的合成事务值一同选择，比较值取自该值经所选转换后的结果。集合夹具保留集合结构：`ARGS` 是以参数名为键的对象，`ARGS_NAMES` 是名称列表，`REQUEST_HEADERS` 是以首部名为键的对象。这明确了规则与夹具的对应关系，但不代表已确认官方解析器接受该规则或其执行语义。它并非 v3.0.17 完整语法的转录，生成规则也不由生成器认证为有效；官方实现仍是行为判定基准。给定相同 Python 运行时、种子和版本时可复现。基于序号的规则 ID 仅在单次运行中唯一。

## 集成需求

批处理框架应读取 JSONL 记录，将规则文本交给隔离的官方实现与候选实现适配器，将事务对象交给事务适配器，保留原始输出，并且只统计已成功对照的唯一用例。在将其视为 §5.3–5.6 验证套件前，还需增加带版本的语法扩充、合法组合/变异模式、缩减器、规范化判定格式及证据清单。应固定并报告 Python 运行时；本实现不新增第三方依赖。
