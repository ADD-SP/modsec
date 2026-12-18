# 加载后的宿主调试观察

只加载一次原始规则文本。在拥有的规则集上，用 `with_phase_observer`
安装 `Observer`，再用 `with_debug_observation_level` 选择级别：

```rust
use modsec::{DebugObservation, DebugObservationLevel, Engine, Observer, PhaseEvent, Request};
#[derive(Debug)]
struct FruitTrace;
impl Observer for FruitTrace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, e: DebugObservation<'_>) {
        // Consume synchronously; copy only if the host needs retention.
        assert_eq!(e.level, 4);
    }
}
let original = Engine.load(
    "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:732001,phase:1,pass,log,msg:'apple'\"\n"
)?;
let observed = original.clone().with_phase_observer(FruitTrace)
    .with_debug_observation_level(DebugObservationLevel::Execution);
let method = String::from("POST");
observed.transaction(Request::new(&method)).process_request_headers()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

`Off`（默认）关闭调试回调。`Execution` 选择现有普通级别 4 子集：
请求头阶段边界、支持阶段中已求值规则的结果、请求体阶段入口及请求头消息保留元数据。
每次 `process_request_body()` 调用在处理前发出 `phase_started:2`，包括空请求体
和重复调用；重复调用仍不重新求值第二阶段规则。
`Audit` 另外选择级别 5 通知：有效审计引擎为 Off 时，在首次日志阶段调用
报告审计引擎未设置。重复日志调用不重复该通知。没有任意数值级别设置器。

`debug_observation_level()` 读取宿主阈值。`debug_log_level()` 和
`debug_log_path()` 仍描述加载的文件配置；宿主选择既不修改这些设置，
也不打开目标。文件和宿主阈值相互独立。现有文件写入错误行为保持不变。

回调携带进程内事务标识、数值阈值及借用的引擎生成文本。不包含请求字节或
展开后的规则消息。宿主决定是否保留数据。现有观察回调独立，不受此阈值过滤。
回调展开式 panic 会被捕获；panic-abort 无法捕获。接收者必须支持并发调用；
没有引入宿主全局锁。

构建方法消耗一个规则集，不改变现有克隆或借用事务。规则集仍为 Send + Sync，
事务输入仍可借用。应先启用流，再共享配置后的规则集。

## 范围与兼容性

本次补齐加载后宿主配置及普通调试接收路径，不代表完整原生调试日志等价。
原生 3.0.17 有公开调试读取器和设置器；隔离水果示例确认了加载后级别
0、4、5 的行为。Rust 流复用有限现有诊断：不含原生事务初始化、URI 阶段
细节、操作符/动作文本及许多其他级别和事件。不逐字复现原生文本或全部顺序。
不要用保留消息或服务器日志回调替代此流。

证据、源码位置、原生原始输出、命令与剩余范围见
[HOST-DEBUG-OBSERVATION-001](../verification/gaps/HOST-DEBUG-OBSERVATION-001.md)。

## 普通配置不适用原因

`DebugObservationLevel::RuleProcessing` 包含 Audit，并新增级别 9 的
`rule_skipped:phase:<phase>:rule:<id>:reason:<directive>` 记录，用于被
`SecRuleRemoveById`、`SecRuleRemoveByTag` 或 `SecRuleRemoveByMsg`
排除的普通单条 pass 规则。记录与实际完成的 `rule_evaluated` 结果保持规则顺序，
使用相同事务标识。这些记录不表示匹配，也不是日志投递回调或保留消息；不输出
请求字节或标签值。现有文件日志级别和规则适用性保持不变。

这是有界诊断投影，不覆盖原生级别 9 的全部诊断。链、多次匹配、控制/自定义动作
规则及连接阶段规则仍不包含在内。不承诺原生重复求值或跨通道回调/调试顺序。
配置排除与运行时 skip/marker 控制的组合不属于此次实测范围。仅使用合成园艺标签
的配对原始输出、命令与限制见 `verification/ordinary-rule-processing/`。

## 有界的普通操作符入口

级别 4 还提供 `operator_execution_started`，在实际普通条件入口发出，位于
运行时跳过/移除之后、变量解析和求值之前。空选择也会进入条件；此事件并不
表示已经执行了值谓词。每个条件一次，而不是每个候选值一次。
支持非链、非 multiMatch 的 pass/SetVar/skipAfter 规则：单一 REQUEST_METHOD 或
REQUEST_URI、没有新增目标的简单字面 TX 目标、单一整个 TX 集合投影。
实际到达的 skipAfter 规则报告入口和结果；被跳过的规则两者都不报告。
不保留标记名称，也不重放操作符。其他操作符入口诊断仍未覆盖。记录包含阶段/规则、操作符类别、静态目标族、
选择类别、配置操作数字节长度、字面/动态类别以及否定标记；不保存输入、
TX 键/值、配置操作数文本或展开后的操作数。入口之后的错误不会伪造完成记录。
事件先于既有结果记录和实际日志交付，不改变结果或宿主效果。
参见 `verification/operator-dispatch/`。

## 携带操作符信息的条件诊断

级别 4 还为 pass/SetVar 规则中实际到达的、非 multiMatch 的请求变量
`@streq`、`@pm`、`@eq` 条件发出 `operator_call` 和
`operator_result`，包括链成员。这扩展了上述仅含类别的入口投影；
新增记录含 Debug 转义的**配置**操作数和选择器文本，但不含被测值、展开后的
操作数或消息/标签。宿主启用此自选通道时应将规则配置文本视为可能敏感的信息。

调用记录在解析/求值之前发出（包括空选择）；结果来自实际完成的条件，并先于
动作。错误不伪造结果。这不是逐候选值谓词跟踪。事务、阶段、编译后规则关联及
从零开始的成员位置保留归属；原生无编号链子成员映射为起始规则关联加成员位置。
运行时跳过的规则及未到达的子成员不发出这两类记录。文件阈值为
`SecDebugLogLevel >= 4`，独立宿主阈值为 Execution 或以上。不声称复现
原生全部事件或逐字措辞。新的本地良性公开 API 配对证据及规范化边界见
`verification/operator-rendering/`。

## 普通规则结果

执行级别（4）下，完成的普通非链、非 multiMatch 谓词新增
`rule_result:phase:<phase>:rule:<id>: Rule returned 0.` 或 `1.` 事件。
原生结果措辞来自实际条件结果（包括否定与空选择），在动作执行前发出。
`Observer::on_debug` 与配置的调试文件分别按自身级别门槛接收。
事务关联保留在回调或文件前缀，阶段和规则关联保留在事件中。
不输出输入值，不重复执行操作符；既有 `operator_result` 和
`rule_evaluated` 事件仍保留。

范围为已到达阶段中普通 pass/SetVar/skipAfter 规则，与 log/nolog 无关。
条件执行失败不生成布尔结果；跳过或移除的规则、SecAction、链、multiMatch
及其他动作策略不新增此投影。此改动补充缺少的可观察事实，并不实现全部原生
诊断字符串或内部断言兼容。未修改的普通 REG 反例配对及复现见
`verification/ordinary-rule-results/`；`REG-ORDINARY-RULE-RESULT-001`
仍保持开放，等待独立确认。
