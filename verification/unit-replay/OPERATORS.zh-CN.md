# UNIT 操作符剩余用例切片（T-2761）

范围仅限验证工具，不修改生产引擎、依赖或官方输入及预期。
`src/operators.rs` 隔离布尔组件适配器，Python 新增允许已有的 `rxGlobal`
及 `noMatch` 公共接口（历史共 24 条）。`operator_slice.py` 验证原始源码摘要及
从零开始的序号，完整登记历史 122 条不支持用例和四条参数错误。
仅显式选择的 25 条普通本地功能用例执行，其余均为 **held（待验）**，
不能算通过、完整执行或兼容。

复现命令见同目录 `OPERATORS.md`；不加 `--execute-ordinary` 时不启动工作进程。
执行得到 21 条普通布尔观测（18 条 `rxGlobal`、三条 `noMatch`），以及一条
初始化失败后的 `ipMatch` 组件布尔观测。22 条均符合未经修改的布尔预期。
捕获组及捕获动作断言单独待验，布尔符合不代表整条夹具通过。另三条
`rxGlobal` 未执行。自测保留人为错误预期的失败控制，不将预期改成实际结果。
未执行原生参照，不声明兼容。

剩余能力：86 条属于缺失引擎操作符（69 `verifyCC`、五 `verifyssn`、
四 `verifysvnr`、三 `verifycpf`、五 `geoLookup`）；六条 `pmFromFile` 缺少
原始资源初始化、查找和读取凭证上下文；六条检测操作符在引擎事务接口已有
支持，但缺少组件接口和 UNIT 覆盖语义，未运行检测器。三条 `rxGlobal` 因
本次普通样例范围而待验。三条 `validateByteRange` 的严格公共初始化真实报错，
UNIT 初始化后状态不可通过公共接口取得，因此后续求值待验，禁止模拟结果。

`unit.cc` 忽略 `init` 的布尔返回后仍求值。`ipMatch.json#16` 使用已有
`initialize_component`，分别记录初始化 false、求值 false；严格生产解析及
规则加载仍拒绝。`validateByteRange.json#1` 空参数、`#2/#3` 参数 `xxx` 保留
严格接口错误，不冒充 UNIT 布尔结果。

`unit_test.cc` 先从 YAJL C 字符串构造字符串，再仅对输入调用 `json2bin`，
参数不执行该解码。JSON NUL 因此先截断；字面反斜杠 x00 则在后续变成字节。
`validateByteRange.json#3` 的有效输入为空而非字节 `00`，本 PR 修正验证转换
并添加两类控制。畸形转义不猜测；本切片不证明所有递归产生的转义行为。

`VERIF-UTF8-FIXTURE-001` 的五条历史差异来自旧的字面文本解码，不能证明
引擎差异。独立证据文件固定这五条原始输入、序号、摘要及当前有效字节，
包括不会被替换的字面反斜杠零。本次未重跑，Gap 保持打开。

无新增或修改 unsafe、FFI 封装、依赖或生产实现。新增 Python 可达的
`Regex::{new,captures_iter}` 间接使用 PCRE2，已向 Driver 报告独立 Safety 范围；
`noMatch` 为安全字符串接口，既有 IP 组件路径不变。不修改转换；另行发现的
`factory-transform-` 前缀切片问题不在本任务内，也不构成转换正确性证据。
仅运行受影响二进制、已有阶段测试、Python 测试及普通三事务示例，不重复
全工作区测试。原始命令、工具版本、源码、结果、干净构建及限制见证据和 PR。

## Synthetic transaction-path Safety reproduction

`tests/stage_stream/rx_global.rs` adds two ordinary synthetic controls, separate
from all official UNIT rows. Run:

```sh
cargo test --locked -p modsec-unit-replay --test stage_stream rx_global -- --nocapture
```

The log prints exact hex-framed requests and raw worker responses. The existing
`--stage` worker calls public Engine/Transaction APIs: rule compilation reaches
`Regex::new_with_match_limit`; evaluating `@rxGlobal (pear|plum)` reaches private
`Regex::captures_global`. Downstream public rules assert all four TX capture
slots for `/pear/plum`. Negative `/apple`, empty subject, and a repeated positive
transaction check no-match, fresh state, and compiled-ruleset reuse. A separate
malformed `(` pattern must return a load error without running the queued
transaction. `LOAD ok 1` is the protocol success marker, not the rule count.

This route is distinct from the component worker's `Regex::captures_iter` route.
There are no engine/dependency/unsafe changes and no native comparison. These
controls do not execute or reclassify any held original row or supplemental
assertion. They supply a reproducible legitimate call path for independent
Safety reassessment, not an implementer Safety approval.

## T-2788 原生双端实测后续

见 [双端操作符观测](PAIRED-OPERATORS.zh-CN.md) 与结构化 Gap
`verification/gaps/UNIT-OPERATOR-PAIRED-001.json`。新的完整 3,955 条台账包含
3,917 条实际一致的双端布尔观测，38 条双端用例仍为 HELD。
历史 126 条残余已有 91 条双端观测（含全部 69 条 verifyCC），35 条仍 HELD。
保留历史原始证据，不把未执行范围虚报为通过。
