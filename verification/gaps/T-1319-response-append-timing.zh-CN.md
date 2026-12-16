# T-1319：响应体附加与阶段时序的成对观测

状态：开放；保留已测差异，不作推测性修复。发现时 SHA：`1125de02c4b6d65e86f33724cf9d1c62f6306f19`。成对证据及复现命令见 [`verification/probes/paired-media/README.md`](../probes/paired-media/README.md)。本记录仅描述两个不同的公开 API 生命周期，不表示 Rust API 应修改调用方缓冲区。保留 `response_body_limit.rs` 既有断言及此前 MIME 选择记录。

检查点 `1e1b5e8e7003e3ebee1bfa3bdb3879a5a915c4d6` 的实现检查：`RUSTFLAGS='-D warnings' cargo build --locked --workspace` 通过；`cargo test --locked --workspace` 通过（全部目标，包括 `response_body_submission` 5/5、既有 `response_body_limit` 5/5、doctests 42/42 和一个 compile-fail doctest）；`RUSTFLAGS='-D warnings' cargo clippy --locked --workspace --all-targets` 通过；`cargo +nightly fmt --all -- --check` 通过。新增提交示例分别使用 Reject 和 ProcessPartial 夹具运行 `RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example response_body_submission -- <config>`，均退出 0，18 行输出记录全部六个输入。`python3 verification/probes/paired-media/T-1342-native/check-observations.py` 通过 41 项原生输出检查，`sha256sum -c verification/probes/paired-media/T-1342-native/SHA256SUMS` 对保留文本材料校验通过。均为实现者自测，非独立验证。

## 观测范围

两端共用一个 `shared.conf`（SHA-256 `2d3588d7bf464daff5be883c56ea25f43f4aa886fa2bd6727e13310d087e34f8`）和 `inputs.tsv`（SHA-256 `f12e9b9415529e9969dde8595431f5d789afef5165c771a9528df1785121a1e4`），每端加载一次规则。两个配置分别由两端成对测量：配置列表 `text/plain`，以及空列表（仅省略该指令的同一规则文件）。每种配置均运行三个独立事务：5 字节上限的 `apple`/`text/plain`；6 字节的 `apples`/`text/plain`；6 字节的 `apples`/`application/json`。两个配置使用字节完全相同的输入文件。均为离线合成水果标签。两种配置均为 `SecResponseBodyAccess On`、上限 5、动作 `Reject`；配置列表版本含 `SecResponseBodyMimeType text/plain`，空列表版本省略该指令。两者均未使用 `SecResponseBodyMimeTypesClear`。

原版 v3.0.17 的 `appendResponseBody` 三例均返回成功。上限内保留 `apple`，已启用且类型匹配时，第 4、5 阶段均有 apple 标记。超限且类型匹配时，附加调用阶段产生 403 干预，原生 API 管理的响应体视图为空；之后各阶段仍返回成功，第 4 阶段的 apple(s) 规则标记缺失，但无条件 P4、P5 标记存在。超限且未配置的 `application/json` 不产生干预，原生保留视图为空，仅有无条件阶段标记。所有情况中原始调用方字节保持不变。空 MIME 列表时，原生 append 对两种超限媒体（包括 application/json）均产生 403 干预；配置 `text/plain` 时 application/json 没有附加干预。两种配置下 Rust 附加均成功，且阶段 4 均拒绝两种超限媒体。

Rust `Transaction::attach_response_body` 三例均成功，并且借用的原始字节保持可见且不变。上限内 text/plain 的第 4 阶段返回 `Continue`；两种超限响应均返回 `ResponseBodyRejected { status: 403 }`，不受 MIME 选择影响。拒绝时不执行第 4 阶段规则；第 5 阶段执行但看不到响应体（仅有无条件 P5 标记）。因此原生附加宿主方法在第 4 阶段前处理上限并更改 API 管理的保留视图；Rust 附加操作仅绑定数据，上限决定在显式执行第 4 阶段时发生。两者调用及生命周期不同。超限的普遍拒绝与现存 Rust `response_body_limit.rs`（包括未选中媒体类型）断言一致。未测试请求侧行为。单凭本组结果不支持通用产品改动。

## 证据

目录保存原生和 Rust 公共 API 客户端源码、同一配置和输入、双方原始 stdout/stderr、环境与依赖信息、初始替代配置输出、既有源/测试与 MIME 文档及校验和。原生运行由参与设计者执行，并非独立验证；Rust 运行是作者自测。原始输出分别记录附加、阶段 3、阶段 4、阶段 5 结果与标记及原始宿主字节。保留既有断言作为不同生命周期的竞争证据。状态在独立复核及 API 契约比较决定前保持开放。

## T-1342 匹配的追加/提交测量

Rust 基线 SHA：`b5a4023fa3a0713c116270df4b96aca50378e61e`（实现前未修改的任务检出）。原生证据归档 SHA-256：`18a1716e9cd9c2e31d684bb38670d942ae49690cfe5f1dbc1d48b37bec27b022`；原生报告：[`T-1342-native/REPORT.md`](../probes/paired-media/T-1342-native/REPORT.md)。修正后的 Reject 配置 SHA-256 为 `9cf2c0be2d0b3e8c98149bc2fcf906392d7a67a922f43a6f7583ad56efd142f7`，ProcessPartial 配置 SHA-256 为 `fbcd8cc8296048fba7aa01b89dd22ebb2d66f03ba76d885e3fb9ccc70392516b`，六行输入夹具 SHA-256 为 `e783e4c7c2a2ad04c41a5fce24764721e135b8d39adf84fef0db7acb01f426ab`。双方客户端使用同一物理配置和输入、GET `/fruit`、HTTP/1.1、响应状态 200、Content-Length、一个 Content-Type、独立新事务，以及 `text/plain` 和明确未选中的 `application/octet-stream`。输入长度为 4（`pear`）、5（`peach`）、6（`banana`）字节，上限为 5。早期提议配置含 `SecResponseBodyMimeTypesClear`，实测未形成选中/未选中的配对；原始材料保留在原生归档 `initial-clear/`，不替代修正后的配对配置。

`initial-clear/` 原始控制有参考价值，但不是 MIME 选中/未选中对照：在 `SecResponseBodyMimeTypesClear` 后显式加入 `SecResponseBodyMimeType text/plain` 时，`text/plain` 和 `application/octet-stream` 的超限 Reject 输入均立即产生 403 干预，阈值内 body 均被保留。两种媒体均不运行第 4 阶段标记，但会运行第 5 阶段标记。针对性回归仅保留这一精确配置的已测行为，不推断没有后续 MIME 条目的 clear 指令。

原生复现：解压归档并运行 `./reproduce.sh`，再运行 `python3 check-observations.py`；单次原生矩阵调用为 `./native "$PWD/Reject.conf" "$PWD/inputs.tsv" each`（替换 ProcessPartial.conf；延迟轮询用 `defer-p4`/`defer-p5`）。Rust 旧 API 基线源码和输出为 [`T-1342-rust-baseline.rs`](../probes/paired-media/T-1342-rust-baseline.rs)、`T-1342-rust-baseline.stdout`、`.stderr`，在指定基线 SHA 干净归档中运行：

```sh
cp verification/probes/paired-media/T-1342-rust-baseline.rs /tmp/modsec-baseline/crates/modsec/examples/_response_probe.rs
cd /tmp/modsec-baseline
RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example _response_probe -- /workspace/verification/probes/paired-media/Reject.conf /workspace/verification/probes/paired-media/ProcessPartial.conf
```

新增 API 源码为 `crates/modsec/examples/response_body_submission.rs`，每个配置分别以 `RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example response_body_submission -- <CONFIG>` 运行。原始输出为 `T-1342-rust-submit-reject.stdout`、`T-1342-rust-submit-partial.stdout`，stderr 分开保存。`T-1342-native/` 包含原生源码、环境、校验和、完整 raw 输出、延迟轮询和隔离输出、最小复现及检查器；不含可执行文件。

**原始观察：** 原生 `appendResponseBody` 对所有输入均返回 1。选中 `text/plain` 的阈值内及等长输入保留完整 body、无干预并执行 P4/P5 标记。选中且超限的 Reject 返回 1、保留空内容；立即干预轮询观察到 active=1、status=403、disruptive=1。继续显式执行 P4 会运行其无条件标记；之后干预轮询为 inactive，status 200 是调用方未更改的默认值，不是响应状态。P5 也运行标记。ProcessPartial 保留 `banan`，无干预并运行 P4/P5。明确未选中的 `application/octet-stream` 无论长度均保留空内容且无干预；不运行 P4 body 标记，仍运行 P5 标记。原始输入字节未变。

未修改 Rust 基线上，旧 `attach_response_body` 成功且 `response_body()` 保持完整借用 host 输入。超限 Reject 只有显式 P4 返回 `ResponseBodyRejected { status: 403 }`，并非提交时决定；ProcessPartial 返回 Continue，host 视图仍完整。新 `submit_response_body` 对选中超限 Reject 立即返回 `intervention_status: Some(403)`、保留长度 0；显式 P4 是另一次调用，返回 Continue 且执行无条件 P4 标记。边界内/等于上限时无干预并完整保留；ProcessPartial 无干预、保留五字节前缀；未选中输入无干预且不保留，P4 body 处理跳过。各路径的原始 host 输入均保持不变，旧 API 及原有大小限制断言不变。

**原始后续阶段差异作为来源证据保留：** 修复前的相同物理配置中，P5 `SecAction` 展开 `logdata:%{RESPONSE_BODY}`。原生运行在未选媒体的空保留体下记录无条件 P5 标记；Rust 基线对未选媒体在 P5 返回 `Err(State(InvalidMacro("RESPONSE_BODY")))`。原始输出与基线源码保持不变。这是实测的不可用响应体 message/logdata 宏差异，不代表存在响应体字节或 P4 Reject。T-1398 对宏行为作窄范围修复；详见 [`../../response-body-logging-macros.zh-CN.md`](../../response-body-logging-macros.zh-CN.md) 及英文版。更新后的永久回归期望与原生一致地投影为空，同时保留原类型化错误观察作为来源记录。原生配对确认记录在 `verification/probes/paired-media/T-1398-native/`；Rust 作者对相同 `minimal.conf` 与 `inputs.tsv` 的运行输出亦在其中。直接目标的“存在但为空”与宏展开明确区分；该直接目标行为不在本次窄范围修复内。

原生结果由参与设计成员测得，两种 Rust 路径由实现者运行，均非独立验证。正确配置的标记规则可能在延迟轮询前消耗原生干预；无规则最小用例则在 P4/P5 后仍观察到干预。因此不能从阶段返回、追加整数或稍后的 inactive poll 推断状态；本次仅以提交后立即轮询观察确认干预。证据整理期间，修正配置的检查器曾与早期 `initial-clear` 原始输出错误配对，检查器发现不匹配。随后从原生归档恢复正确根目录输出，重新运行 `python3 verification/probes/paired-media/T-1342-native/check-observations.py`，41 项均通过。此为证据整理错误，不是引擎结果。范围限于合成 ASCII、单个完整响应体、上限 5、两个字面 MIME、已配置 MIME 策略、On/AccessOn 和当前标记规则；不声明流式处理、通用 MIME 规范化、AccessOff 或普遍轮询行为。
