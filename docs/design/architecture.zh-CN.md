# 原生同步引擎契约

状态：实现提案，尚非已实现 API，也不声明兼容性。参考为未经修改的
ModSecurity v3.0.17；首个集成目标为 CRS v4.31.0。英文对应文件为
`architecture.en.md`。

## 所有权、生命周期与 API

加载、编译、执行均为同步调用；核心不需要也不启动异步运行时。集成层自行调度阻塞工作。
拟议签名（符号说明，不是可执行示例）：

```text
EngineBuilder::build(self) -> Result<Engine, ConfigurationError>
Engine::compile(&self, sources: &mut dyn SourceResolver) -> Result<Arc<RuleSet>, LoadError>
Engine::transaction<'input>(&self, rules: Arc<RuleSet>, metadata: Metadata)
    -> Result<Transaction<'input>, TransactionError>
Transaction::request_headers(&mut self, input: Headers<'input>) -> Result<StageOutcome, TransactionError>
Transaction::request_body(&mut self, input: Body<'input>) -> Result<StageOutcome, TransactionError>
Transaction::response_headers(&mut self, input: Headers<'input>) -> Result<StageOutcome, TransactionError>
Transaction::response_body(&mut self, input: Body<'input>) -> Result<StageOutcome, TransactionError>
Transaction::finish(&mut self) -> Result<StageOutcome, TransactionError>
```

请求头之前还须提供连接与 URI 输入步骤。元数据、头名称和值、URI、体均为字节，
不假定 UTF-8。包装类型使用 `Cow<'input, [u8]>`，头和分块使用其向量。
借用输入在后续阶段仍可读取；拥有型输入允许宿主立即复用缓冲区。借用须覆盖整个
事务，而不只是一次调用；仅修改或超出借用期保留时复制。流式分块可分别保留，
仅消费者要求连续字节时合并。作用域线程可移动含非静态借用的事务；非作用域线程
需要足够长生命周期或拥有型输入。不得擦除生命周期。

`Engine: Send + Sync`，`RuleSet: Send + Sync`；`Transaction<'input>: Send`，
不承诺 Sync。使用编译期正向断言和借用编译失败测试，不为满足约束手写 unsafe trait
实现。Engine 持有不可变注册表与共享服务。事务持有服务和规则的 Arc 快照，故 Engine
可先析构。创建事务时拒绝注册表身份不兼容的规则集。编译后规则不可变；重载创建新
Arc，不改变旧事务，宿主为新请求发布选中的 Arc。

运行时状态机返回强类型阶段转换错误；须模拟参考实现的提前终止、重复输入和日志行为，
不可假定 HTTP 输入总是良构。StageOutcome 区分继续、干预和完成；干预包含状态码、
重定向与参数，错误另行返回。冻结 API 前用参考夹具明确重复调用行为。
持久状态通过显式服务定义逐键原子性、时钟与过期契约，不使用全局执行锁。
临时缓冲、捕获、控制覆盖和事务集合不跨请求共享。

## 工作区与模块边界

| 组件 | 职责／契约 | 依赖 |
| --- | --- | --- |
| modsec-types | 字节范围、源 ID、强类型诊断、不可变公共值 | 初期仅标准库 |
| modsec-seclang | 生成式 Lexer/Parser、源映射、语法树；不执行 | types、所选生成器 |
| modsec-engine | 公共门面、注册表、编译器、不可变 IR、同步运行时 | types、seclang、窄后端包装 |
| 按需后端包装 crate | PCRE2/XML/injection 的资源所有权及受检 FFI | 有依据的原生库 |
| tools/* 工作区成员 | 参考适配器、差异工具、生成器、基准 | 可依赖引擎，禁止反向依赖 |

初期编译器与运行时采用可独立测试的模块，不急于逐功能拆 crate。
Lexer/Parser/AST 不承诺 Send/Sync。前端返回带字节范围的语法和诊断，而不是执行回调。
编译器按源顺序处理名称、阶段计划、链、默认值、删除与 include；仅加载成功返回
不可变规则集。不承诺回滚外部 include 解析或宿主服务副作用，这些须另行定义并与
参考实现对照。Resolver 负责 include 策略、路径身份、有序展开、循环／资源错误和
源码所有权。续行／反转义保留原始源映射，不在词法分析前全局规范化字节。
私有 IR 不是兼容性表面；运行时仅消费编译计划和服务，不重解析规则。

## 扩展契约

构建 Engine 前在 Builder 注册具名工厂，构建后冻结。工厂在编译规则时校验和编译参数。
共享工厂与编译扩展实例需要 Send + Sync，事务局部扩展状态仅需 Send。
不对前端临时状态或从不跨线程的回调统一施加这些约束。重复名称与内置覆盖策略产生
强类型配置错误，不隐式覆盖。

| 公共 trait 类别 | 输入／输出 | 修改边界 |
| --- | --- | --- |
| Operator | 字节与只读求值上下文 -> 匹配、拥有型捕获或错误 | 不任意修改事务 |
| Transformation | 字节 -> 借用原值或拥有型转换值 | 输出借用绑定输入，不绑定临时缓冲 |
| Action | 显式动作上下文 -> 效果／错误 | 受控修改事务，效果有序 |
| Variable | 选择器与只读上下文 -> 有序具名字节值／错误 | 初期拥有型结果，后续优化借用 |
| Observer | 同步有序事件与只读快照 | 不可变更事务，不保留事件借用 |

注册扩展使用对象安全 trait，内部内置功能可使用具体类型。不使用异步 trait 方法，
持久化锁内不调用回调。观察事件区分求值、匹配、捕获、变量／效果变化、干预和完成，
包含事务／规则／阶段身份与序号。事件仅用于观测，不要求复制参考内部执行顺序；
可观察动作和日志顺序仍须兼容。诊断 Observer 不能成为兼容性观测的唯一来源。
扩展返回强类型错误，不打印或静默变成不匹配。宿主扩展 panic 在 Rust 内传播，不承诺
统一捕获；原生回调必须阻止展开越过 FFI。

错误实现 Error、Display，保留来源链、类别及可选源 ID／字节范围／行列。
区分配置、词法、语法、编译、资源、扩展和阶段错误，调用方无需解析消息。
日志交给配置的输出端／事件，不写 stdout/stderr。

## 里程碑与验收门槛

1. 前端试验：生成式字节 Lexer/Parser、范围、续行／引号／宏夹具、非法输入测试和
   依赖审计。没有生成器失败的具体证据不得退回手写前端。
2. 纵向切片：安全同步 API、单条完整规则贯穿阶段、五类扩展、借用输入保留、作用域
   线程移动及重载测试。小操作符子集不等于 CRS 兼容。
3. CRS 集成：完整 v4.31.0 规则／配置及官方测试，比较实际加载、阶段、捕获、状态、
   动作、干预和日志。
4. 完整兼容：其余 v3.0.17 功能、官方测试及跨事务持久行为、归档最小反例。
5. 验收后优化：独立最终验证、覆盖率门槛和一亿组新生成、去重后有效用例；兼容后优化。

每个里程碑需要独立审查和绑定 SHA 的证据。纯设计文档仅需文档／示例检查；实际
API／跨模块实现变更需要全面随机验证（一百万有效用例），不能借文档豁免。
unsafe/FFI 影响对象清单逐项需要独立安全报告；本设计变更没有 unsafe 实现。
引导期缺项须登记，不能标记通过。两名隔离生成器作者和两套独立关键差异工具由 Driver
安排；本设计不是共享验证算法，不得通过本团队转发隔离作者材料。

实现 PR 必须逐项检查新增锁定的传递／构建／开发 crate 发布已超过 336 小时，记录来源
时间并执行 audit/deny。使用 Edition 2024、稳定生产工具链、nightly fmt、拒绝警告的
构建／Clippy 和 llvm-cov。原生包装记录版本、线程和生命周期并专项验证 unsafe。
生产不链接 libmodsecurity。参考执行只用隔离本地合成输入，不向外部发流量，不预先插桩。
