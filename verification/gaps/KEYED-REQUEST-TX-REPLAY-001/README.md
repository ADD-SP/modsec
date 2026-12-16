# KEYED-REQUEST-TX-REPLAY-001

## English

Status: fixed in `T-1521` at `1a7d9fa37a186493818c544905e2aed4db751665`; permanent API regression: `cargo test -p modsec --test keyed_request_header_candidate_setvar --locked`.

This synthetic fixture uses ordinary pass/log actions and duplicate fruit-labelled request headers. The original public discrepancy motivating this work is reported in #793 comment 7757600160, with direct Rule 71120 agreeing and downstream TX readers 71121/2 differing. The prior short fruit fixture is retained below; the full participating-designer native v3.0.17 measurement bundle is now included in `native-evidence/` (sources, shared TSV inputs, both configs, and captured outputs). It tests duplicate orientations, 2/3/repeated-identical/single/missing/empty values, case-insensitive selector spelling, fresh transactions and `t:none`/`t:lowercase`.

On the expanded native fixture, each full config ran 10 transactions and retained 114 messages. For `X-Pear-Basket=Quince`, `x-PEAR-basket=Plum`, native direct and downstream TX value readers both report Quince; the action trace is Plum then Quince and the hit count is 2. Thus replay order differs from candidate multiplicity. Reversing input yields Plum direct/TX and Quince then Plum trace. Three distinct values likewise produce 3 actions in reverse order and retain the first candidate's TX value. Three identical values produce count 3. Single, fresh, miss, and empty controls are included. Lowercase changes values but not original retained key spelling or counts. Full details, caveats, checksums and bilingual source report are in `native-evidence/REPORT.md`; native reproduction is `cd native-evidence && bash reproduce.sh`.

Native fixture reproduction (requires `pkg-config modsecurity` reporting 3.0.17 and a C++ compiler):

```sh
g++ -std=c++17 verification/gaps/KEYED-REQUEST-TX-REPLAY-001/native.cpp -o /tmp/keyed $(pkg-config --cflags --libs modsecurity)
/tmp/keyed verification/gaps/KEYED-REQUEST-TX-REPLAY-001/rules.conf verification/gaps/KEYED-REQUEST-TX-REPLAY-001/input.tsv
```

Observed official outputs (hex decoded): `both`: direct=`apple`, downstream TX=`apple`; `rev`: direct=`pear`, downstream TX=`pear`; `single`: `apple`; `miss`: no fruit-rule message. Names are matched case-insensitively. The permanent Rust tests assert retained direct logdata remains `apple`, TX is `apple` for `apple,pear`, `pear` for `pear,apple`, and lowercase transformation contexts are used for TX copies.

The correction reverses only the candidate replay for scalar TX assignments on keyed REQUEST_HEADERS selectors; it does not change multiplicity, direct match metadata, request-name selectors, unkeyed selectors, response handling, or unrelated request collections. Permanent Rust API coverage includes both duplicate orientations, lowercase transformation, three-candidate multiplicity, single and fresh transactions, and a nonmatching key. Native source and Rust API observations use synthetic fruit labels only. They are conformance evidence for this bounded selector/effect behavior, not a claim of complete compatibility.

## 中文

状态：已在 `T-1521` 的 `1a7d9fa37a186493818c544905e2aed4db751665` 修复；永久公开 API 回归测试：`cargo test -p modsec --test keyed_request_header_candidate_setvar --locked`。

本合成夹具使用普通 pass/log 动作及重复果实名请求头。完整原版 v3.0.17 参与设计者测量包位于 `native-evidence/`，包含源码、共享 TSV 输入、none/lowercase 配置和原始输出；报告、SHA256、局限及复现命令见其中双语 `REPORT.md`。对 Quince、Plum 两个重复值，原版直接结果及下游 TX 值均为 Quince，而动作轨迹顺序为 Plum、Quince，计数为 2；反向输入则方向相反。三值及重复同值的计数分别保持 3，亦测量单值、fresh、miss、空值、大小写不敏感查找和 lowercase。lowercase 转换值但不改原始保留名称或计数。此前短版 apple/pear 测量和复现脚本也保留在仓库。

修复仅调整 keyed REQUEST_HEADERS 标量 TX 赋值的候选重放顺序；不改变重复项数量、直接匹配元数据、请求头名称选择器、无键选择器、响应处理或无关请求集合。永久 Rust 测试覆盖两种方向、lowercase、三候选数量、单值、新事务和未匹配键。原版参与者证据不等于独立验证；结论仅限上述合成行为，不声称完整兼容性。
