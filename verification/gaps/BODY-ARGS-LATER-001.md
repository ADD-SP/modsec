# BODY-ARGS-LATER-001: parsed body arguments in later phases

- **Category/status:** function gap / implementation and regression coverage added; independent PR review pending.
- **Scope:** successful URL-encoded and JSON request-body argument parsing followed by phase 3, 4, or 5 evaluation. No file parts or delimiter behavior.
- **Reference:** unmodified installed libmodsecurity 3.0.17 (`pkg-config --modversion modsecurity` reports `3.0.17`; supplied official archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`).
- **Source revision:** T-812 base `cd305020061683b7f013675b2322b15960a37942`; implementation/test revision `1c9dd2bb5d48ef84387323009e17ee15c361742b`.

## Inputs and observations

The compact rules target the parsed `fruit=pear` value in a later phase and deny with status 418. Each transaction first executes request-header and request-body phases; phase 4 additionally uses response body access and a response body, and phase 5 executes the full prior pipeline. URL-encoded input also includes a query `fruit=query` control and repeated body fields `fruit=pear&fruit=plum`. JSON uses `{"fruit":"pear"}` and the processor-qualified ordinary argument name `json.fruit`.

On the official implementation, `verification/gaps/body-arguments-later-phase.cpp` compiled against the installed public C++ API with `c++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)`. The six runs (`phase=3,4,5` × `URLENCODED,JSON`) all loaded two rules and reported `denied=1 status=418`. This establishes that a successfully parsed body argument remains observable in each tested later phase for these inputs.

The Rust regression is `crates/modsec/tests/body_fields_later_phases.rs` and is run with `cargo test --locked -p modsec --test body_fields_later_phases`. It checks URL-encoded phases 3–5, JSON phase 3, response-body stage setup, the query-source control, repeated-value order (selecting the second value), per-transaction isolation, and caller-provided form-argument precedence. The regression passed at the revision above. Workspace regression command `cargo test --workspace --locked` also passed at that revision. This report does not claim exhaustive equivalence or exercise malformed body error paths.

## Implementation

After successful parse, later phase request views borrow the transaction-retained parsed name/value bytes without parsing the body again. Existing supplied form arguments take precedence. Body parsing status and errors are not changed by the projection.

## JSON source-membership regression follow-up

The later-phase projection previously attached retained JSON arguments as form arguments. This preserved aggregate `ARGS` but incorrectly populated `ARGS_POST`, `ARGS_POST_NAMES`, and the form count. The projection now retains the JSON source via `with_json_arguments`; URL-encoded projection and explicit form-source precedence are unchanged. No body reparse or parser/message/observer behavior was changed.

`crates/modsec/tests/body_fields_later_phases.rs::later_json_projection_remains_combined_only_not_form_membership` uses synthetic `{"fruit":"pear"}` JSON and checks phase-3 combined `ARGS`/`ARGS_NAMES` positive selection, `ARGS_POST`/`ARGS_POST_NAMES` negative selection, and zero `ARGS_POST_COUNT`. Existing tests retain JSON later-phase visibility, URL-encoded later-phase behavior, repeated controls, and host-supplied form precedence. Focused test command: `cargo test --locked -p modsec --test body_fields_later_phases` (4 tests) and `cargo test --locked -p modsec --test json_args_membership` (1 test). These are local implementation regressions, not an independent native comparison; native v3.0.17 follow-up remains assigned separately.

## Native v3.0.17 membership measurement

Participating Designer evidence is retained as artifact `28840a85-18da-4cbc-8e4c-e3a192ae4031` (SHA-256 `e093cb5ce64d8a55f795b97e1318982d19d3ff2dffea5d2723a8d10f8c857380`). It contains the unmodified native public-API client and source/config/fixtures, exact ordered inputs, complete stdout/stderr, environment/source integrity and license/advisory notes, and reproduction script. The report identifies the installed reference as ModSecurity 3.0.17 and verifies 487 C/C++/lexer/parser files against the supplied upstream release archive. This is participating design evidence, not independent Rust verification. The source used only the installed public C++ API; no instrumentation or network requests.

The retained run compiles using `g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o client`, runs `./client rules.conf cases.txt > raw.out 2>raw.err`, and verifies deterministic stdout by comparing against a rerun. All three commands returned exit 0. The trace comprises ten ordered synthetic transactions on one loaded ruleset, with phase 2 and phase 3 observations, benign JSON/form fields only, pass/log rules and no disruption. For `{"apple":"pear"}`, both phases report `ARGS:json.apple` positive and named `ARGS`/`ARGS_NAMES` counts of 1, while `ARGS_POST`/`ARGS_POST_NAMES` selectors are negative and their counts are 0. By contrast, an ordinary form field literally named `json.apple` appears in both combined and POST views with count 1. JSON empty, missing-field, and `{}` controls distinguish zero from one count; JSON with query `json.apple=plum` has combined count 2 and POST count 0, while the corresponding form control has combined count 2 and POST count 1. The final JSON transaction after interleaved form transactions repeats the original counts, and phase 2/3 counts agree. The exact output and fixture bytes are in the artifact; this summary is not a substitute for them.

Limits: the native run covers only these ten synthetic phase-2/3 cases. It does not test Rust host-injected argument precedence, response-body phases, multipart, nested arrays, malformed JSON, or internal reparse behavior. Observable unchanged counts show no duplicate values in these measured views, not that native internals do not parse more than once. No claim is made that the native comparison independently validates the Rust fix.

### 原版 v3.0.17 成员资格测量

参与设计者证据保存在 artifact `28840a85-18da-4cbc-8e4c-e3a192ae4031`（SHA-256 `e093cb5ce64d8a55f795b97e1318982d19d3ff2dffea5d2723a8d10f8c857380`）。其中包含原版公开 API 客户端、源码/配置/夹具、精确有序输入、完整 stdout/stderr、环境与源码完整性、许可证/公告记录以及复现脚本。报告将参照实现确认为安装的 ModSecurity 3.0.17，并将 487 个 C/C++/lexer/parser 文件与指定上游发布包核对一致。此为参与设计者证据，不是 Rust 独立复验；仅调用已安装的公开 C++ API，未插桩或发起网络请求。

保留的复现命令为 `g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o client`、`./client rules.conf cases.txt > raw.out 2>raw.err`，并通过重跑比较 stdout 是否确定；三条命令均返回 0。共在同一规则集上按序运行十个合成事务，观察 phase 2 和 phase 3；仅使用良性 JSON/表单字段，规则为 pass/log 且不干预。`{"apple":"pear"}` 在两个阶段都匹配 `ARGS:json.apple`，命名 `ARGS`/`ARGS_NAMES` 计数为 1，而 `ARGS_POST`/`ARGS_POST_NAMES` 不匹配且计数为 0。相反，普通表单字段即使名称为 `json.apple`，也同时出现在 combined 和 POST 视图，计数均为 1。JSON 空值、缺失字段及 `{}` 控制用例区分零与一；JSON 加查询 `json.apple=plum` 时 combined 计数为 2、POST 为 0；对应表单用例 combined 为 2、POST 为 1。表单交错后最后再次运行 JSON，计数仍与起始相同，phase 2/3 计数一致。精确输出与夹具字节均在 artifact 中；本摘要不能代替原始证据。

局限：原版测量仅覆盖这十个合成 phase-2/3 用例；未覆盖 Rust 宿主注入字段优先级、响应体阶段、multipart、嵌套数组、错误 JSON 或内部是否重解析。可观察计数未变化仅表明这些视图中没有重复值，不证明原版内部不会重复解析。不得据此声称原版对 Rust 修复进行了独立验证。
