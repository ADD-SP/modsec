# T-1652 — repeated phase-five evaluation and finalization

Status: measured native/Rust finalization difference; this PR adds an opt-in pre-finalization repeated-evaluation API, while preserving once-only ordinary finalization. Category: semantic difference. Original Rust baseline: `75a8e1e6d22da64bcfe926b8b135505ea3266735`.

## T-1685 paired follow-up (author-side; not independent verification)

The source-only `t1685-paired/` directory contains the paired reproduction, shared physical rule/input fixtures, native and before/after Rust client sources, separate stdout/stderr captures, commands, environment/build metadata, source/lock/license provenance checks and a bilingual report. Its recorded actual AFTER endpoint is `be7ed70c73605805d6d86be58c5ce584b653830b`; BEFORE is the task base `8542d81c6971b4cd43e867de4ac31a9d497157fb`. The later current PR head `9fa6afb49d6fabae8ff7677053617ff6a1aaacc4` changes regressions and docs after that paired run; it is not represented as an endpoint run in the archive. The latest changes do not alter the evaluator/API implementation.

The native client confirms repeated ordinary phase-five calls and ordered message/state readbacks for the original apple rule plus a later ordinary pear-labelled TX observer rule, a no-message state control, fresh miss/hit transactions, and already selected phase-four body bytes. Rust explicitly opts into `evaluate_logging()` twice, then calls ordinary `process_logging()`; three evaluations are observed. Default Rust remains once-only. A subsequent native call still evaluates, while post-finalization Rust returns a typed lifecycle error. This does **not** claim all native finalization behavior is fixed or that native finalization has Rust's typed lifecycle contract. No audit/sink dispatch, network traffic, intervention or security test was exercised.

The repeated evaluator expands reachability of the existing header-index and detector FFI wrappers/extern calls; their bodies/contracts are unchanged, and there is no new unsafe impl. The paired report is not §6.4 Safety evidence. Current-head per-object Safety evidence and the FFI reviewer gate remain required before merge. See the paired report for exact commands, raw observations and limitations.

## Seguimiento pareado T-1685 (evidencia del autor; no es verificación independiente)

El directorio `t1685-paired/` conserva una reproducción con solo fuentes: fixtures físicos compartidos de reglas/entrada, clientes nativo y Rust antes/después, capturas separadas stdout/stderr, comandos, metadatos del entorno/construcción, comprobaciones de procedencia de fuentes/bloqueo/licencias e informe bilingüe. El endpoint AFTER realmente ejecutado es `be7ed70c73605805d6d86be58c5ce584b653830b`; BEFORE es la base de tarea `8542d81c6971b4cd43e867de4ac31a9d497157fb`. El head actual del PR `9fa6afb49d6fabae8ff7677053617ff6a1aaacc4` añade regresiones y documentación después de esa ejecución pareada; el archivo no afirma haber ejecutado ese endpoint. Esos cambios posteriores no modifican la implementación del evaluador/API.

El cliente nativo confirma llamadas ordinarias repetidas de fase cinco y lecturas ordenadas de mensajes/estado para la regla original de manzana y una regla posterior ordinaria de pera que observa TX, un control con estado pero sin mensajes, transacciones nuevas de miss/hit y bytes de cuerpo ya seleccionados en fase cuatro. Rust usa explícitamente `evaluate_logging()` dos veces y después la finalización ordinaria `process_logging()`, observando tres evaluaciones. El flujo Rust predeterminado sigue siendo de una sola evaluación. Una llamada nativa posterior vuelve a evaluar; Rust devuelve un error tipado de ciclo de vida tras finalizar. Esto **no** afirma que se haya corregido toda la semántica nativa de finalización ni que la finalización nativa tenga el contrato de error tipado de Rust. No se probaron dispatch de auditoría/sink, tráfico de red, intervenciones ni seguridad.

El evaluador repetido amplía la alcanzabilidad de wrappers/extern existentes de índices de cabecera y detectores FFI; cuerpos/contratos no cambian y no hay nuevos `unsafe impl`. El informe pareado no constituye evidencia Safety §6.4. Antes de merge siguen siendo necesarios informes Safety por objeto para el head actual y la revisión FFI requerida. El informe pareado contiene comandos exactos, observaciones originales y limitaciones.

## T-1685 配对补充（作者侧证据；非独立验证）

`t1685-paired/` 保存仅含源文件的配对复现：共享的物理规则/输入夹具、原生与 Rust 前后版本客户端、分离的 stdout/stderr 原始捕获、命令、环境/构建元数据、源码/锁文件/许可证来源检查及中英双语报告。实际执行的 AFTER 为 `be7ed70c73605805d6d86be58c5ce584b653830b`；BEFORE 为任务基线 `8542d81c6971b4cd43e867de4ac31a9d497157fb`。当前 PR head `9fa6afb49d6fabae8ff7677053617ff6a1aaacc4` 是该配对运行后增加回归和文档的版本；归档没有声称运行过此 head。这些后续改动不影响 evaluator/API 实现。

原生客户端证实了普通 phase-five 重复调用及有序消息/状态读取：原始 apple 规则、后续普通 pear 标签读取 TX 的规则、无消息但状态变化的控制、新事务 miss/hit，以及已由 phase 4 选定的 body 字节。Rust 显式调用两次 `evaluate_logging()`，再调用普通 `process_logging()`，观察到三次求值；默认 Rust 流程仍只求值一次。原生后续调用仍执行，Rust 在最终化后返回类型化生命周期错误。**这不表示已修复原生全部最终化行为，也不声称原生最终化具有 Rust 的类型化生命周期契约。** 未测试审计/sink dispatch、网络流量、干预或安全行为。

重复 evaluator 扩大了既有 header-index 与 detector FFI wrapper/extern 调用的可达性；其实现/契约未改动，且没有新增 `unsafe impl`。此配对报告不是 §6.4 Safety 证据。合并前仍须针对当前 head 提供逐对象 Safety 证据及 FFI reviewer gate。精确命令、原始观测和局限见配对报告。

## Design decision and evidence

Phase five currently finalizes a transaction: it evaluates phase-five rules at most once, and records audit eligibility from the resulting messages/status. An ordinary repeat evaluation is not equivalent to reopening that phase. Rule evaluation can mutate TX and other collections, emit rule messages/observer events, run arbitrary registered actions, and affect final audit selection. Replaying after finalization cannot safely distinguish ordinary rule effects from duplicate final notifications, audit/sink writes, resource commits, or terminal actions. Resetting the phase guard would reopen a finalized transaction and violate the required observer/finalization invariants. Therefore this increment preserves the measured difference rather than adding a misleading no-op or unsafe replay API. A future opt-in would require an engine-level contract separating repeatable rule evaluation from one-time finalization and explicitly specifying effects/actions; alternatively callers can create a fresh transaction for each independent request, or use a separate non-finalizing explicit rule-evaluation API if such semantics are designed and validated.

Native source `native.cpp` uses the v3.0.17 public C++ API, shared physical in-memory rules and fresh transactions, and calls `processLogging` three times per transaction. Rule: phase 5, `REQUEST_METHOD @streq GET`, `pass,log`, fixed local synthetic label `fruit`, and `setvar:TX.counter=+1`. Native returned success (`1`) each time and the message count progressed 1, 2, 3 for each fresh transaction. This demonstrates actual repeated ordinary evaluation, not merely repeated return values. There is no configured audit/debug sink, persistence, intervention or external traffic. The Rust client `rust.rs` uses the public Rust API and identical rule text. It observes one message and TX counter `1` after the first call, and still one / `1` after the second. A miss stays empty on both calls. Thus current Rust's repeated call is idempotent after finalization, unlike native ordinary phase-five rule evaluation.

## Reproduction

Environment: installed public ModSecurity `pkg-config --modversion modsecurity` = `3.0.17`; engine source supplied at `/opt/modsecurity-3.0.17`; Rust workspace locked dependencies. No custom audit/debug sink or persistence is configured. Native build/run:

```sh
g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1652-native
/tmp/t1652-native
```

Rust:

```sh
cargo test --locked -p modsec --test repeated_logging
```

`native.raw` contains the captured native stdout/stderr. Native's default server logger emits its normal warning on each `log` action because no callback is installed; this is the engine's default behavior, not an explicitly configured sink. The report compares public return values and rule-message count; the Rust regression additionally verifies public TX counter values. The native probe intentionally avoids private TX-collection internals. It exercises matched repeated calls and three fresh transactions, not no-match native behavior, concurrent calls, sink or persistence interactions, or terminal action combinations. No assertion is made about those unmeasured cases.

## 中文

状态：已测得语义差异；本次不提供 opt-in 重放 API。类别：语义差异。Rust 基线：`75a8e1e6d22da64bcfe926b8b135505ea3266735`。

阶段五当前会完成事务最终化：最多求值一次，并根据消息/状态记录审计资格。普通重复求值并不等价于重新打开该阶段。规则可修改 TX 等集合、产生消息和观察者事件、运行任意注册动作，并改变最终审计选择。最终化后重放无法安全地区分普通规则效果与重复的最终通知、审计/日志 sink 写入、资源提交或终止动作。因此本增量保留实测差异，不增加误导性的空操作或不安全重放 API。未来 opt-in 需要引擎级契约，将可重复规则求值与一次性最终化分离，并明确动作效果；替代方案是每个独立请求创建新事务，或另行设计并验证非最终化的显式规则求值 API。

`native.cpp` 使用 v3.0.17 公共 C++ API、共享内存规则和新事务，每事务调用三次 `processLogging`。规则匹配 GET，phase 5，`pass,log`，合成标签 `fruit`，并执行 `setvar:TX.counter=+1`。原生每次返回成功 `1`，消息数按 1、2、3 增加；三个事务分别如此。这证明真实重复求值。无配置审计/调试 sink、持久化、干预或外部流量。Rust 客户端 `rust.rs` 使用相同规则文本。Rust 首次调用后为一条消息、计数 `1`，第二次仍为一条及 `1`；未匹配规则两次均无消息。故当前 Rust 重复调用在最终化后幂等，与原生普通 phase-five 求值不同。

环境、命令及局限见上文。`native.raw` 保存原生 stdout/stderr；未安装回调时原生日志动作会触发默认 server logger 警告，并非显式配置 sink。对照原生公开返回值和消息数，Rust 回归另检查公开 TX 计数。原生探针不读取私有 TX 集合。尚未覆盖原生 miss、并发、sink/持久化交互或终止动作，不推断这些范围的行为。

## Raw client captures (review follow-up)

The paired raw captures are now split by stream to avoid the native logger's stderr interleaving:

- `native.stdout` and `native.stderr`: freshly rebuilt public v3.0.17 client, run with `g++ -std=c++17 verification/gaps/T-1652-repeated-phase5/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1652-native && /tmp/t1652-native >/tmp/t1652-native.stdout 2>/tmp/t1652-native.stderr`, then copied byte-for-byte. `native.stderr` contains nine default logger warnings (three evaluations for each of three transactions); `native.stdout` contains the load result, return values and message counts.
- `rust.stdout` and `rust.stderr`: actual public Rust integration-test process output at revision `3aa23939a793e2231f24def608d204c63e8b04a6`, captured using `cargo test --locked -p modsec --test repeated_logging -- --nocapture >/tmp/t1652-rust.stdout 2>/tmp/t1652-rust.stderr`, then copied byte-for-byte. `rust.rs` is the matching test source; output order of Rust tests is runner-defined, but transaction labels and values identify each case. It includes two fresh positive transactions and one miss, each with two ordered calls. Assertions are part of that public-API client.

The native client has no TX counter read: it checks only native public success and public rule-message count, and does not claim an internal native counter observation. Rust checks the public TX counter. These captures are direct process streams (no filtering or normalization); neither run configures audit/debug sinks, persistence, interventions, or external traffic. Native logger diagnostics go only into the separately preserved stderr file. The original combined `native.raw` was removed to avoid ambiguous stream ordering.

### 原始客户端捕获（审查补充）

现按 stdout/stderr 分开保存原始输出，避免原生默认 logger 的 stderr 与 stdout 交错：`native.stdout`、`native.stderr` 是重新编译并运行 v3.0.17 公共 API 客户端所得；`rust.stdout`、`rust.stderr` 是在指定 Rust revision 上实际运行公开 Rust 集成测试所得。精确命令见英文部分。`rust.rs` 是对应测试源，含两个独立正例事务和一个 miss，每个按序调用两次；断言检查消息与公开 TX 计数。原生端只检查公开返回值和规则消息数，不声称读取内部 TX 计数。捕获未过滤、未规范化，且不配置审计/调试 sink、持久化或干预。旧的混合 `native.raw` 已删除。
