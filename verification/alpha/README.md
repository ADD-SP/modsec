# Alpha standalone rule generator

`generate_rules.py` is an independent, data-only case generator. It does not link to
or invoke the rule engine and does not submit generated content to a service. It uses
Python 3's standard library only.

The supported production shapes are based on the official ModSecurity v3.0.17
grammar in `src/parser/seclang-parser.yy` (`expression`, `variables`, `op`, `act`,
and `actions`) and token spellings in `src/parser/seclang-scanner.ll`. The lists are
an intentionally bounded initial subset, not a claim of complete grammar coverage.
Before compatibility runs, expand catalogs against the complete pinned official
grammar and validate with the unmodified reference implementation. Grammar-derived
templates produce benign rules; the tool never executes them.

```sh
python3 verification/alpha/generate_rules.py --seed 17 --count 3 --mode grammar
python3 verification/alpha/generate_rules.py --seed 17 --count 3 --mode mutations
```

JSONL is the default and includes stable indices and mode; `--format seclang` emits
one directive per line. `grammar` generates valid-template candidates,
`combinations` systematically enumerates mixed-radix combinations of variable,
operator, transformation, and phase catalogs (with a benign `pass` action), and
`mutations` applies one syntax-oriented mutation to each candidate. A seed and count
fully determine output. Invalid mutation cases are candidates only; acceptance must
be established by a comparator, never assumed by this tool.

## 中文说明

`generate_rules.py` 是独立的纯数据用例生成器，不链接或调用规则引擎，也不会向服务提交生成内容。它仅使用 Python 3 标准库。

支持的产生式形态依据 ModSecurity v3.0.17 官方文法
`src/parser/seclang-parser.yy`（`expression`、`variables`、`op`、`act`、`actions`）及
`src/parser/seclang-scanner.ll` 中的词法单元拼写。当前列表是有意限定的初始子集，
并不代表完整覆盖。兼容性验证前，应对照固定版本的完整官方文法扩充目录，并由未修改的
参考实现验证。模板生成的是无害规则，工具不会执行规则。

JSONL 为默认格式，包含稳定的索引和模式；`--format seclang` 每行输出一条指令。
`grammar` 生成合法模板候选，`combinations` 以混合进制方式系统组合变量、操作符、转换函数和阶段目录（并使用无害的 `pass` 动作），
`mutations` 对每个候选施加一次语法变异。种子和数量完全决定输出。变异结果只是候选，
必须由比较器确定接受或拒绝，生成器本身不作判断。
