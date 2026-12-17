# 最新主线集成后的普通捕获组合验证

使用 Swarm merge_base 干净集成主线 e5e2147632c78517bb7d7f36f9da2c1a0a6cc5d9
（含 #1096、#1234），保留两侧提交，集成检查点为
0d2916e213786984d45743ead9d31aa78b1af3b9。旧测试及旧产物不计作本次组合结果。

combined.conf 在同一普通独立 pass/log 规则集中组合查询与表单名称模式捕获、
请求与响应头名称捕获、GET/POST 命名参数和方法混合选择器、相邻 TX 写入及立即
回读、后续 @contains/@streq 和最终捕获日志。六个独立事务复用规则集，覆盖交错
重复、反序、两种单值、空值和不匹配标签。不执行链、multiMatch、检测器、策略、
外部流量或安全行为测试。

集成检查点上的 first-inputs.tsv 首行：原版表单累计 >Clover>Dahlia，Rust 为
>Dahlia。首次失败日志为不可变产物 0a57a18c-6a90-4c73-821e-a35998ed977a，
SHA-256 为 38b13d5da97bbf8770b2dbb772c5a4f17442d41dd1a114a465604fe4ddfc75e3。
新发现登记为 FORM-NAME-PATTERN-CAPTURE-REPLAY-001，由 T-2583 / agent-6155
负责。与头捕获问题不同，表单名称模式缺少重复捕获 TX 回放资格及配对字典顺序调度。
作者曾在临时提交 07ea022dfe02099205390a657461208de9f2123f 实现有限修复，收到独立
归属指令后立即撤回，#1239 不再包含表单生产修复。

重复表单完整失败回归及全部断言保留，显式忽略并等待 T-2583，不计通过。另建
single-form-inputs.tsv 对照，仅单个表单名称命中，同时保留重复/反序查询和头名称、
相同混合选择器，使用新实测 single-form.native 作为期望，以区别本 PR 与既存表单
差异。原头测试及断言不变。

执行 `sh verification/header-capture-union/reproduce.sh /tmp/header-capture-union`：
新原版公开接口客户端链接未修改的 3.0.17，检查新输出与 expected.native 一致，
再仅执行新的单表单组合 Rust 测试。测试比较全部保留消息、观察者投递及十三个最终
TX/回读字段，并打印原始 Rust 观察结果。version.txt 仅记录新测量的非敏感版本
白名单；Cargo 锁定依赖并继承构建标志，无插桩。六个单表单对照事务流一致，重复表单完整测试仍为已知失败待修回归，不计验收通过。仅为作者
有限功能证据，不替代独立验证、§6.4 或完整兼容性证明。原回归及其来源未改变；
当前提交的构建、回归、格式及 Clippy 回执分别记录在 #1239。

§6.4 清单：改动求值器和普通 @streq/@contains 路径本身没有 unsafe/FFI，不是专项
对象。项目 Regex 安全外观内部也无 unsafe，仅调用第三方 PCRE2。唯一包含项目
Rust unsafe 的源码为 crates/modsec/src/detector.rs。变化的 TX 累计可经事务请求头、
请求体或响应头阶段进入 evaluate::request_headers，再经后续 TX 规则及
MethodOperator::DetectSqli/DetectXss 间接到达以下四个对象：
- modsec::detector::detect_sqli(&[u8])
- modsec::detector::detect_xss(&[u8])
- modsec::detector::modsec_detect_sqli(*const c_char, usize) -> c_int
- modsec::detector::modsec_detect_xss(*const c_char, usize) -> c_int

对应 C 全局桥接函数位于 crates/modsec/detector_abi.c，名称为 modsec_detect_sqli
和 modsec_detect_xss，随后进入固定原版实现。无新增 unsafe impl。上述实现及契约
未变，但生产者值流变化，Driver 须安排新提交独立专项验证；作者不执行检测器，
也不将旧 Safety 回执视为覆盖新提交。
