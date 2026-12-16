# T1518 — generated JSON member versus colliding query key

- **Category/status:** semantic difference; addressed in this PR, independent confirmation pending.
- **Scope:** retained `logdata` interpolation of combined colon `ARGS:name`; generated JSON members and an ordinary query argument with the same name.
- **Finding:** public integrated comparison #790 review 6364080641 reports native v3.0.17 selecting the JSON member for `POST /grocer?json.label=quince` with `{"label":"medlar"}`, while integrated Rust selected `quince` in retained data. Swapping values reproduced the inverse discrepancy; ordinary message and TX readers agreed. The report also says the paired clients used fresh instances, shared physical fixtures, and source-only controls. Historical introduction is unknown.
- **Repair:** for retained combined `ARGS:` interpolation choose the first matching form member, then first matching generated JSON member, then first matching query member. Existing message/TX resolution and source-specific selectors are unchanged. A focused permanent public-request regression checks both value orders, JSON-only and query-only members, phase-2 retained data, later phase-2 and phase-5 reads, and TX.
- **Local regression command:** `cargo test -p modsec --test setvar_argument_macros --locked` (13 passed on `026d16edf8ce65f73ba6addb82e9a572b14a7bc4`).
- **未决 / limitation:** this is targeted Rust regression evidence, not a new native C++17 replay. Independent confirmation of the observed native precedence is pending. No broader JSON/body-parser claim is made.

## T1518 — 生成 JSON 成员与同名查询参数

- **类别/状态：** 语义差异；本 PR 已修复，等待独立确认。
- **范围：** 合并冒号形式 `ARGS:name` 的保留 `logdata` 插值；生成的 JSON 成员与同名普通查询参数。
- **发现：** 公开集成对照 #790 审查 6364080641 报告，原版 v3.0.17 在 `POST /grocer?json.label=quince`、正文 `{"label":"medlar"}` 中为保留数据选择 JSON 成员，而集成 Rust 选择 `quince`。交换值后出现相反差异；普通消息和 TX 读取一致。报告还说明双方使用了独立新事务及相同物理夹具，并测试了单一来源控制。引入时间未知。
- **修复：** 保留的合并 `ARGS:` 插值依次选择首个匹配表单成员、生成 JSON 成员、查询成员。现有消息/TX 解析和来源专用选择器不变。新增永久公开请求回归，覆盖两种值顺序、仅 JSON/仅查询成员、第 2 阶段保留数据、后续第 2/5 阶段读取及 TX。
- **本地回归命令：** `cargo test -p modsec --test setvar_argument_macros --locked`（提交 `026d16edf8ce65f73ba6addb82e9a572b14a7bc4` 上 13 项通过）。
- **未决 / 局限：** 这是定向 Rust 回归证据，不是新的原生 C++17 对照。原版观察到的优先顺序仍待独立确认；不对更广泛 JSON/请求体解析作声明。
