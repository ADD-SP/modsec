# RESPONSE_CONTENT_LENGTH late-phase semantics / 第四、五阶段长度语义

## Scope and provenance / 范围与来源

**English.** This record corrects only the former assertion that an absent body never exposes `RESPONSE_CONTENT_LENGTH`. Public paired report #7782164662 on PR #974 records reproducible native v3.0.17 counterexamples at integrated Rust endpoint `1d76d01942bf768e122857a8075c435b34ad22f2`, including ordered raw outputs, versions, commands, shared fixtures and source-built native client. In addition to selected absent P4 length and unavailable P5 macro, it showed the remaining selected-absent P5 scalar mismatch: minimal rule 984322 expands native `len=[0]` but Rust `len=[]`; fruit rules 987509 and 987510 showed the same for fresh absent 200/204 transactions. The cases are finite synthetic fruit-label pass/log examples only. These are pre-fix observations, not post-fix evidence. Original #969 source provenance remains in `verification/gaps/response-absent-p4-empty-1933/`.

**中文。** 本记录仅修正“响应体缺失时 `RESPONSE_CONTENT_LENGTH` 一律不可见”这一旧断言。PR #974 公开配对报告 #7782164662 记录了集成 Rust 版本 `1d76d01942bf768e122857a8075c435b34ad22f2` 上可复现的原生 v3.0.17 反例，包含有序原始输出、版本、命令、共享夹具及从源码构建的原生客户端。除已选中 P4 缺失体长度及 P5 不可用宏外，还发现已选中 P5 标量差异：最小规则 984322 原生展开 `len=[0]`，Rust 为 `len=[]`；水果规则 987509、987510 在新鲜缺失体 200/204 事务中同样如此。用例仅为有限合成水果标签 pass/log 示例。这些是修复前观察，不是修复后证据。#969 原始来源仍保存在 `verification/gaps/response-absent-p4-empty-1933/`。

## Corrected observations / 修正后的观察

Two independent roots share the response-body rule-facing projection, but are not the same defect:

1. **Selected P4 direct scalar (root A):** after body access and MIME selection, native phase-four rules resolve an absent body as an empty body for `RESPONSE_BODY` and `RESPONSE_CONTENT_LENGTH` (length zero). Rust's #969 synthetic P4 view incorrectly masked the length scalar. Declared `Content-Length` values 0 or 4 do not determine this value. Explicit empty remains zero; actual four-byte fruit remains length four. Root cause: the phase-four empty evaluator projection carried a marker that suppressed scalar length as though it were unavailable.
2. **Unavailable P5 macro (root B):** access Off, unselected, or missing MIME retains native phase-five `RESPONSE_BODY` empty behavior, while `RESPONSE_CONTENT_LENGTH` is unavailable: ordinary target resolution has no values and macro interpolation is empty (not `0`). Rust's P5 empty body projection made its scalar length appear as zero and macro output `[0]`. Root cause: the synthetic P5 body projection was not independently marked as scalar-length-unavailable; macro expansion also lacked the native empty expansion for this scalar.

The fix scopes length unavailability to an unselected/unavailable P5 projection; selected P4's synthetic empty projection remains available with length zero and that projection is carried into P5. Macro interpolation maps unavailable `RESPONSE_CONTENT_LENGTH` to empty, while ordinary target lookup remains unavailable. Host `response_body()` / retained readback preserve `None` versus `Some(&[])`; no upload, body content, or submission observer event is fabricated. #969 `RESPONSE_BODY` behavior, segmented bodies, typed errors, and phase gates remain unchanged. Regression now also requires selected-absent direct P5 `@streq 0` and message/logdata `[0]`, fresh selected 204, and unselected P5 unavailable/empty.

**中文。** 两个根因不同，但共用响应体规则视图：

1. **已选中的 P4 直接标量（根因 A）：** 响应体访问及 MIME 选择成功后，原生第四阶段将缺失响应体视为空体，因此 `RESPONSE_BODY` 为空且 `RESPONSE_CONTENT_LENGTH` 为零。#969 的 Rust 合成 P4 视图错误地屏蔽了长度标量。声明的 `Content-Length` 为 0 或 4 均不决定该值；显式空体仍为零，实际四字节水果内容长度为四。根因：P4 空体求值视图携带了错误的“长度不可用”标记。
2. **不可用的 P5 宏（根因 B）：** 响应体访问关闭、MIME 未选中或缺失时，原生第五阶段仍将 `RESPONSE_BODY` 作为空值，但 `RESPONSE_CONTENT_LENGTH` 不可用：普通目标没有值，宏展开为空（而非 `0`）。Rust 的 P5 合成空体视图令长度变为零，宏输出 `[0]`。根因：P5 合成体未独立标记长度不可用，且宏展开缺少该标量的原生空值行为。

修复将长度不可用限定于未选中/不可用的 P5 视图；已选 P4 合成空体长度仍可用且为零，并延续至 P5。不可用的 `RESPONSE_CONTENT_LENGTH` 在宏插值中展开为空，普通目标查找仍不可用。宿主 `response_body()` / retained readback 仍区分 `None` 与 `Some(&[])`；不伪造上传、内容或提交观察事件。#969 的 `RESPONSE_BODY` 行为、分段响应体、类型化错误及阶段门控保持不变。回归现要求已选缺失体 P5 直接 `@streq 0` 及消息/logdata `[0]`、新鲜 204，以及未选中 P5 不可用/空值。

## Minimal counterexamples and regression / 最小反例与回归

`minimal.conf` and `minimal-disabled.conf` below are the shared minimal paired configurations from public item #7781595677; both engines consume identical configuration/case bytes. Public item #7781595677 preserves full matrix and raw ordered Rust/native observations for absent, explicit empty, real fruit bytes, no/0/4 declared lengths, fresh transactions, statuses 200/204, selected/unselected/missing MIME and access On/Off. Selected P4: native direct-zero message and macro `len=[0]`, pre-fix Rust only macro. Unavailable P5: native `len=[]`, pre-fix Rust `len=[0]`. Original #969 absent/empty cases and controls are retained in the evidence directory above.

`crates/modsec/tests/response_content_length.rs` permanently checks selected absent P4 zero, explicit empty zero, actual body versus declared header, access-Off/phase-3 controls, unavailable P5 macro empty, selected-absent P5 direct and retained zero, fresh 204, and unselected controls. `response_body_submission` remains the shared suite for #969 body/readback/events, selected/missing/unselected MIME, access matrix, fresh reuse and segmented submissions. Rust-only readback and Observer claims are not attributed to the native implementation.

Post-fix paired evidence is retained as artifact `c084dcc9-8f6b-4b13-a3b4-9c8c3c4ac43c` (SHA-256 `28b5dcb12e550b2cfe08d017cc566580dd13c655bd25a35fefdf1ab744c840af`). It contains source-built v3.0.17 and Rust client sources, identical physical rule/input files, exact commands and versions, raw builds/runs and ordered results. At PR #979 head `b71c79582008b1ff826c77d2c79aa8cb50863f40`, participating paired runs found agreement across selected, access-Off, minimal, disabled, and isolated-minimal rows; original absent 984322 and selected absent 200/204 now produce zero. This finite measurement is participating evidence, not independent verification or acceptance. Rust-only distinctions are covered separately: `response_content_length` asserts selected absent host and retained readback remain `None`, while `response_body_submission::selected_absent_response_body_matches_phase_four_empty_but_stays_absent` checks absent versus explicit-empty readback and observer call/submission-event behavior. Borrowed source/body identity and absent-versus-empty coverage remains in that shared target. The focused post-change verification is not a re-labeling of the public report's before outputs. Scope is these finite ordinary pass/log cases, not a general compatibility claim.

The complete pre-fix source/data/raw-output archive for public reproducer #7782164662 is also committed at `verification/gaps/response-content-length-late-phases/evidence/paired1981/` (restored from artifact `cdfcd7c3-8a8e-46c4-8bed-7a09ce9e8e6f`, verified SHA-256 `b84bbceaadf9a89815f62b0023db6a98a36c50ac29462e4e9af2a58344ac9322`). It includes the full public comment, exact shared fixtures, both source clients, commands, versions, raw ordered observations and normalized comparison. Treat these as pre-fix outputs only.

**中文。** 下方 `minimal.conf` 与 `minimal-disabled.conf` 是公开条目 #7781595677 中双方共享的最小配置；两端读取完全相同的配置及用例字节。公开条目保留缺失、显式空体、真实水果字节、无/0/4 长度声明、新事务、200/204、MIME 已选/未选/缺失及访问开关的完整矩阵和 Rust/原生有序原始观察。已选 P4：原生有 direct-zero 消息及 `len=[0]` 宏，修复前 Rust 仅有宏；P5 不可用：原生 `len=[]`，修复前 Rust 为 `len=[0]`。#969 原始缺失/空体案例及控制仍保存在上述证据目录。

`crates/modsec/tests/response_content_length.rs` 永久覆盖已选 P4 缺失体零长度、显式空体零长度、真实体与声明头差异、访问关闭/阶段 3 控制、P5 不可用宏空值、已选 P5 直接及宏零值、新鲜 204 和未选控制。`response_body_submission` 仍为共享测试目标，覆盖 #969 体读取/Observer、MIME 选择矩阵、新事务及分段提交。Rust 专有读取和 Observer 结论不冒称为原生验证。

修复后配对证据作为 artifact `c084dcc9-8f6b-4b13-a3b4-9c8c3c4ac43c` 保存（SHA-256 `28b5dcb12e550b2cfe08d017cc566580dd13c655bd25a35fefdf1ab744c840af`），包含从源码构建的 v3.0.17 与 Rust 客户端、完全相同的物理规则/输入文件、精确命令和版本、原始构建/运行及有序结果。在 PR #979 head `b71c79582008b1ff826c77d2c79aa8cb50863f40`，参与配对运行在 selected、access-Off、minimal、disabled 和 isolated-minimal 行一致；原始缺失体 984322 及已选缺失体 200/204 现均为零。此有限测量属于参与实现者证据，并非独立验证或验收。Rust 专有区别另有覆盖：`response_content_length` 断言已选缺失体宿主与 retained 读取仍为 `None`；`response_body_submission::selected_absent_response_body_matches_phase_four_empty_but_stays_absent` 检查缺失与显式空体读取差异及 observer 调用/提交事件。借用源/体身份及缺失/空体覆盖也在该共享目标中。定向修复后验证没有冒充公开报告的修复前输出。范围仅限这些有限普通 pass/log 用例，不作普遍兼容性声明。

公开反例 #7782164662 的完整修复前源码/数据/原始输出档案已提交至 `verification/gaps/response-content-length-late-phases/evidence/paired1981/`（由 artifact `cdfcd7c3-8a8e-46c4-8bed-7a09ce9e8e6f` 恢复，并验证 SHA-256 为 `b84bbceaadf9a89815f62b0023db6a98a36c50ac29462e4e9af2a58344ac9322`）。其中包括完整公开评论、双方共用夹具、两个源码客户端、命令、版本、有序原始观察及规范化比较。该证据仅代表修复前输出。

## Minimal rule files / 最小规则文件

`minimal.conf` (selected P4):

```apache
SecRuleEngine On
SecResponseBodyAccess On
SecResponseBodyMimeType text/plain
SecRule RESPONSE_CONTENT_LENGTH "@streq 0" "id:984321,phase:4,pass,log,msg:'direct zero',logdata:'%{RESPONSE_CONTENT_LENGTH}'"
SecAction "id:984322,phase:5,pass,log,msg:'macro',logdata:'len=[%{RESPONSE_CONTENT_LENGTH}]'"
```

`minimal-disabled.conf` (P5 unavailable control):

```apache
SecRuleEngine On
SecResponseBodyAccess Off
SecResponseBodyMimeType text/plain
SecAction "id:984322,phase:5,pass,log,msg:'macro',logdata:'len=[%{RESPONSE_CONTENT_LENGTH}]'"
```
