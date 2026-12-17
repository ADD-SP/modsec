# validateByteRange 单元组件投影与公开加载

状态：ordinal 1–3 已有共享的安全 Rust 组件执行路径；待独立审查及集成复验。
ordinal 7 不在本增量范围内；不据此宣称 §5.2 全部完成或关闭整个 Gap。

历史发现版本：`217927245ae66c93b5797358020c6fd7e56e106c`。
本增量基线／发现版本：`0f389ba454d4e71585332ee991936ebd42269c55`。
实现检查点：`e7e36a4a499c666868eb791780dd1e25d70027b7`。
附加 T-2460 检出经核对为 `38392fe18b763a7c1883e53fb76c4bb5adc96c1f`，未修改。
设计前已阅读公开 #1182 讨论；保留其公开规则准入与 UNIT 组件执行的区别。

## 来源与结果

原版归档 `/opt/modsecurity-v3.0.17.tar.gz`，SHA-256：
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
成员 `modsecurity-v3.0.17/test/test-cases/secrules-language-tests/operators/validateByteRange.json`。
本次仅使用零起始 ordinal 1–3，完整原始记录、C++ 探针、源文件哈希／摘录、原始双方输出和重现脚本保存在
[component-ordinals-1-3](VALIDATE-BYTE-RANGE-UNIT-PROJECTION-001/component-ordinals-1-3/)。

| ordinal | 参数 | 原输入 | 预期 | 原版/Rust 初始化 | 原版/Rust 实际值 | 断言对 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 空 | `TestCase` | 1 | 失败/失败 | 1/1 | 通过/通过 |
| 2 | `xxx` | `TestCase` | 1 | 失败/失败 | 1/1 | 通过/通过 |
| 3 | `xxx` | JSON `\u0000` | 0 | 失败/失败 | 0/0 | 通过/通过 |

原版 `test/unit/unit.cc` 中 `OperatorTest::init` 不检查 `init` 返回值，
`perform_unit_test_once` 随后进行组件求值。构造函数将整张位表清零；上述参数的
初始化在任何位置位之前失败。求值只读取已初始化的位表并向有效的 RuleMessage
添加偏移，不执行规则或事务阶段。因此这三个组件调用不需要制造无效或未初始化状态。

**对历史 ordinal 3 解释的澄清：** `test/unit/unit_test.cc` 中
`UnitTest::from_yajl_node` 把 `YAJL_GET_STRING` 的 C 字符串赋给 `std::string`，
再调用 `json2bin`。因此原 JSON NUL 在组件求值前已成为空字符串，实际输入长度为零，
而不是一个 NUL 字节。这三个选定记录在赋值后没有待 `json2bin` 替换的转义。
空表对非空输入返回 true，对空输入返回 false；不能只根据初始化失败推断返回值。
原输入与预期均不改动，此处仅复现原 UNIT 的输入投影，不改变引擎输入语义。

历史记录还包含 ordinal 7：`0-255` / `Ð\u0090` / `ret:0`。
先前证据说明两端公开加载接受该参数，Rust 普通执行没有干预；当时并没有原版公开事务
执行的独立观测，不能把原测试预期当作观测。本次没有重放该记录。
历史 ordinal 3 普通公开规则在两端均拒绝；不能由 UNIT 的 false 推导公开准入成功。
原公开回归命令仍为 `cargo test -p modsec --test phase1 validate_byte_range --locked`。

## 实现与边界

Rust 公开 `ByteRange::parse` 和私有 UNIT 测试共享 `compile_component`／`initialize`
及未改变的 `matches`。组件从全零表真实初始化，分别返回实际组件与初始化结果。
公开加载在错误时仍丢弃组件；不放宽规则接受，不添加公开 API，不返回伪造常量，
不识别特定测试输入，不添加生产对验证工具的依赖。

永久测试位于既有 lib 测试目标的
`validation::tests::ordinary_unit_range_components` 模块，可单独选择。
分别检查初始化错误、实际输出、预期断言，并确认每个参数的公开 parse 仍然失败。
正常 `65-90` 控制检查 `ABC`、`Hello` 与空边界，并比较生产和 UNIT 路径。
既有错误／边界、公开 phase1 和 §2.1 回归均保留。

原版探针仅调用公开组件 `Operator::instantiate`、`init`、`evaluate`，使用正常空规则集、
事务及 RuleMessage 作为有正确生命周期的上下文，不加载或执行无效规则。
不运行语料驱动器、其他原记录、私有接口、插桩或外部流量。
运行时报告 v3.0.17；相关安装源码与原版归档逐字节相同；不使用可选组件。
§6.4 直接／间接受影响对象清单为空：改动仅为安全数组、切片和整数操作，
未引入到项目 unsafe／FFI 对象的新路径。既有无关 FFI 不在该组件执行路径中。
依赖、Cargo.lock、FFI 与 unsafe 契约均未改变。

重现：从仓库根目录运行
`bash verification/gaps/VALIDATE-BYTE-RANGE-UNIT-PROJECTION-001/component-ordinals-1-3/reproduce.sh`。
环境：Linux x86_64，rustc/Cargo 1.100.1，nightly rustfmt 1.12.0-nightly，
继承目标 Rust flags `-D warnings` 和 sccache；ModSecurity 3.0.17、YAJL 2.1.0、
C++17、`/usr/local` 共享库。无新增依赖。
准确 head 的构建、定向回归、Clippy 与格式检查报告分别在 PR 留档。
本次只修复缺失的组件投影，不改变畸形规则准入；仍待独立复验。
