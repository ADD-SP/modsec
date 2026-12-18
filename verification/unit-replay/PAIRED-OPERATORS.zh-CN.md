# 原始 UNIT 操作符双端实测（T-2788）

## 设计与复现

基线 `da3a5173b552570f4a17e6f3c827643c5d0917cb` 已含 #1322 与 #1324。
此次仅修改验证工具，不改生产代码、官方输入/预期、依赖或锁文件。
`paired_operators.py` 按固定摘要与原始顺序绑定全部 29 个文件、3,955 条操作符用例；
缺失、重复、被修改的来源会拒绝。预期值不会发送给任何引擎。

原生客户端调用未经插桩的 v3.0.17 工厂、init 与 evaluate，逐例新建事务；
即使 init 返回 false，也按官方 unit.cc 的方式继续求值并保存真实结果及错误。
Rust 使用现有公开组件；verifyCC 通过公开 Engine.load、请求头阶段、消息与
TX 读取执行。引擎加载不冒充原生组件调用。无法原样表示的操作数保持 HELD。

```sh
verification/unit-replay/reproduce_operators.sh /tmp/unit-operators
```

保留继承的 Cargo 配置，构建/测试/Clippy 使用 locked、offline。
逐条保存官方记录、有效字节、原始请求/输出/错误、退出码与断言。
字节转换遵循官方 C 字符串截断、重复替换（先 x 后 u）、低字节规则；
不确定的转换保持 HELD。只执行本地普通功能与保护性夹具，不向外部目标发送测试流量。

## 实测边界

* 3,955 条全部登记；3,917 条双端布尔观测一致，零差异。
* 官方 ret：原生 3,920 通过、35 HELD；Rust 3,917 通过、38 HELD。
* 3,692 条初始化可对照：3,623 条 IpMatch 组件初始化，69 条原生 verifyCC
  初始化与 Rust 规则加载。其余 225 条 Rust 初始化未观测，不默认通过。
* 原始用例未声明 capture/output 断言。25 条 re_groups 是官方加载器/判定器
  未读取的内部元数据，单列而不算通过。七条独立普通 KAT 另测布尔正负例，
  其中五条启用捕获，实际核对 verifyCC、rx、rxGlobal 的 TX:0；不计入官方分母。
* 六条原生协议故障控制均须退出 2、无观测。六条 Python 测试覆盖来源/预期篡改、
  帧与关联校验、HELD 不执行、缺少进程、超时和字节转换。

历史 126 条残余已有 91 条双端观测：69 verifyCC、18 rxGlobal、三 noMatch、
一条初始化失败的 ipMatch；剩余 35 条仍 HELD。总体 38 条 HELD 为：
12 条剩余校验和操作符（基线能力/API 不可用）、六条 SQLi/XSS（不执行安全载荷）、
六条 pmFromFile（缺文件初始化上下文）、五条 geoLookup（配置/资源语义未支持）、
六条 rx/rxGlobal 的 8/11/12 号安全语言夹具，以及三条 validateByteRange 1–3 号。
最后三条原生 init 失败后仍求值得到原始预期；Rust 严格公开解析器拒绝且无失败后
组件公开接口，因此保留原生结果、双端求值保持 HELD，不伪造零表结果。

结果中的 compatible 仅表示实际布尔、默认/声明输出及可观测初始化一致，
**不是 §5.3 完整引擎兼容性结论**。完整阶段、日志、变量后效与超出 TX:0 的捕获仍未覆盖。

## 来源与工程检查

实测源码为 `2ef18ccc4c7dee1e9603a020d1b0114330500e57`；
`1ee6c699dd652e9a2e4d49c51d39558efdd7f568` 仅追加 offline 构建参数和进程故障测试，
执行器/适配器源码未变。来源快照摘要：
`924da913a8a26666398016cf803b9d547b0af47e4a2156e4505d8604d074b297`；
结果摘要：`84c03dc2568037a24b1de97d5d3c7d0cb4b492d4e548e930e82a52e9aaba4b8e`。
证据 artifact `462c6b7a-e8c2-4fd3-bd10-06a7bb74dee0`
（SHA-256 `e2abd2283ae89cf3612017d85342995cb6c7fa22a7a2e101dfdc9b19e3d05352`）包含完整原始输入输出、KAT/故障控制、命令和版本。
仅采集明确允许的环境变量。官方包摘要为
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`；
pkg-config 与运行时均确认 3.0.17，库/官方测试源码/锁文件摘要和 PCRE2 版本见 commands.log。45 个操作符与测试源码
文件均与官方归档逐字节一致，见 pristine-source-check.json。

新增 Rust 定向测试两条通过；受影响 crate 的 22+3+14 共 39 条通过，含 §2.1
事务复用与隔离回归。六条 Python 测试通过；既有 Python 回归 56 条通过，一条可选转换客户端测试因未提供其环境变量保持 HELD
（由 T-2776 负责）；既有 phase1 verify_cc 三条定向回归通过。
无预热、共享 sccache 或编译产物的干净容器在上述 1ee6 提交 locked/offline 构建，
39 条 Rust 测试通过；只传入 registry 源码缓存。此前一次未采用的干净构建自动下载了
Cargo registry 依赖；保留的干净验证明确 offline，功能测试未向外部发送流量。
受影响 all-target Clippy -D warnings 与 nightly fmt 检查通过。
原生第三方头文件警告通过 -isystem 隔离，未修改官方代码或关闭项目 Rust 警告。

## §6.2 / §6.4 完整变更清单

无新/升级依赖、锁文件或依赖准入变化；原生库仅用于验证，生产不链接它。
直接 Rust 变更是 process_line 分派和私有 paired_operators::process/execute 及安全测试，
无 unsafe 函数/块/impl/FFI 声明。间接调用 Engine::load、RuleSet::transaction、
Request::with_uri、Transaction::process_request_headers/messages/tx_get、既有正则与
verifyCC、既有字节组件；均未修改，也未改变 unsafe 契约或不变量。
项目自写 unsafe 位于 detector::detect_sqli/detect_xss 及其 C ABI 声明，相关操作符
明确不提交执行，因此没有受影响的项目 Rust unsafe/FFI 对象。
PCRE2 经既有安全第三方 API 调用；原生 C++ 工厂/init/evaluate/TX 读取/析构是未修改
参考库调用，不是 Rust FFI 包装。该清单不构成安全证明，独立审查须随接口变化重核范围。

## 剩余适配跟进（T-2808）

本节仅更新上述实测数量与剩余范围，不覆盖历史记录。以 #1341 的 38 条
操作符待测记录及 #1334 的转换清单为起点，仅修改验证工具，使用现有公开
校验操作符、固定本地短语文件和**未配置数据库**的地理查询。不修改生产代码、
官方来源、原始输入/预期、依赖或锁文件。

实测可执行版本 `d3bed59ce991c21a34b3a3c63e3f361a11581074`，任务
`job-0000000000004845`，证据包 `cd0b3be5-a691-460f-b9f1-3513ed3180e5`，
SHA-256 `86e59021750f4aeae84ee0749aae422e4a266724fe458edc6e79553d947e8d38`。
仍用上文复现命令，保存全部 3,955 条原始记录、原始进程请求/结果、固定来源快照、
版本、运行时 v3.0.17 标识、GeoIP/MaxMind 构建配置、本地资源摘要、源码/归档核验、
命令和白名单环境变量。无插桩、数据库配置、域名解析或外部流量；原生
`Utils::GeoLookup::lookup` 在 `NOT_LOADED` 状态先返回 false，不进入解析器或数据库。
每个全新原生上下文不加载任何配置。

| 实测 | 之前 | 现在 |
|---|---:|---:|
| 原始操作符记录 | 3,955 | 3,955 |
| 双端布尔相同 | 3,917 | 3,939 |
| 双端布尔不同 | 0 | 0 |
| 双端待测 | 38 | 16 |
| 初始化双端观测 | 3,692 | 3,769 |
| 原生 ret 断言通过 / 待测 | 3,920 / 35 | 3,943 / 12 |
| Rust ret 断言通过 / 待测 | 3,917 / 38 | 3,939 / 16 |

实际新增：12 条原始 verifyssn/verifycpf/verifysvnr、六条 pmFromFile、四条
geoLookup，新增双端记录的原始 ret 断言均通过。校验参数与输入原样传递，不用
合成标识符替换。文件原始相对参数在两端采用相同
`/opt/modsecurity-3.0.17/test` 来源上下文；调度前按归档及
`local-resources.json` 验证资源内容。原有 pm/rx/rxGlobal/validateByteRange
新增 55 条构造初始化观测，新增 22 条双端记录各增加一条，合计 +77。
公开引擎接纳明确标记 `public_engine_load`，不宣称它等价于原生组件初始化的全部语义。

另外 170 条无状态 Rust 函数调用没有适用的公开初始化接口，明确记为
`not_applicable_stateless_public_component`，不伪造 true。12 条排除记录无观测，
四条尝试双端执行保留原生观测和 Rust 错误后无求值。25 条内部 `re_groups`
元数据保持单列；原始用例未声明捕获/输出断言。另有 12 个真实双端 KAT 与六个
原生协议错误控制通过，不加入官方分母。

### 精确剩余阻塞（原始零基位置）

`evidence/T2808/original-residuals.json` 逐条保存原始 38 条的当前状态、实际观测和错误。
剩余 **16** 条：

* `operators/geoLookup.json#1`：原始参数 `TestCase`；原生初始化成功，无数据库
  返回 false。Rust `compile.rs` 明确拒绝非空参数。适配器不得删除参数；这是公开加载
  限制，而非缺少资源或可推测的 false。
* `operators/validateByteRange.json#1,#2,#3`：保留原生初始化失败后继续求值的
  实测结果。Rust `ByteRange::parse` 严格拒绝，公开 API 没有失败后仍可执行的组件。
* `operators/detectSQLi.json#0–2`、`operators/detectXSS.json#0–2`：任务仅允许
  惰性普通数据，因此排除安全语言操作符/载荷执行。
* `operators/rx.json#8,#11,#12`、`operators/rxGlobal.json#8,#11,#12`：非普通
  安全语言夹具被排除，不执行。

配置数据库的地理查询不在本次范围；原始 UNIT 上下文没有配置数据库，镜像存在
数据库不能作为改变原始上下文的理由。不宣称完整阶段、日志或状态等价。

`transformations/escapeSeqDecode.json#5` 仍为待测，不计新增。
原版 `unit_test.cc::json2bin` 匹配 `\\xga`，随后 `%3x` 未消费十六进制且没有赋值，
局部 `unsigned int p` 保持未初始化。原始输入和预期输出的转换均分别不确定，
执行该转换不能提供可信确定基准。原例、最小转换输入和永久禁止调度回归位于
`verification/gaps/UNIT-RESIDUAL-ADAPTATION-001/`。不伪造值、不插桩、不修补官方来源。
#1334 的 11 条 phpArgsNames 共同预期偏离及 base64Decode NUL 差异保留，不自行关闭。

### 检查、依赖和受影响对象

* 锁定离线构建与 41 条 Rust 测试（24 单元、三工厂、14 阶段）通过，含 §2.1
  有序事务回归。七条 Python 操作符正常/错误/认证/故障测试、12 条真实双端 KAT、
  六条原生协议错误控制在证据任务通过。
* 11 条转换测试使用真实双端客户端全部通过，无跳过，含原始不确定转换禁止调度回归；
  证据 `b5879d68-adb2-466c-b31c-69bb07b4fcd0`。
* 无预热/共享 sccache 的干净容器，转入的仅为 Cargo 注册表源/缓存；在
  `965fc4a1a2a2ba8b21a41e1a3894775cb0ab6132` 锁定离线构建和 40 条测试通过，
  证据 `d4edbaa0-625f-4bf8-b259-4a46cab2a0e3`。随后同一干净环境对新增地理
  Rust 源码重新构建并通过全部 41 条测试，证据
  `7e87f6b6-5387-44ea-ba68-e3d8910881aa`；源码 SHA-256
  `21cf7578548d08096256542cc78b1e47aaae84d47aa6d0c3921436d040b44dde`。
* 受影响全部目标 Clippy `-D warnings` 与 nightly 全工作区格式检查在实测任务
  分别通过。不重复全工作区测试，不宣称完整覆盖或兼容。

§6.2：无直接、传递、构建、开发依赖新增/升级、依赖特性或锁文件变更。
原生参考客户端仅用于验证，不链接到生产引擎。

§6.4 直接修改的 Rust 对象：私有 `operators::process`、`paired_operators::execute`
及其安全测试；通过未变的 `process_line` 调度。Python 修改 `execute`、`parse`、
`local_resource`、`summary`、常量与测试；Shell、资源清单、C++ reference main 均仅验证。
无新增/修改 unsafe 函数、内部含项目 unsafe 的安全函数、unsafe impl、Rust FFI
声明/包装、契约、泛型约束或生命周期/线程不变量。

间接受影响生产对象：`Engine::load`、`RuleSet::transaction`、`Request::with_uri`、
`Transaction::{process_request_headers,messages,tx_get}`、既有校验/正则编译求值；
`PhraseMatcher::{from_file_relative_to,from_file,from_file_contents,from_phrases,is_match}`、文件/路径读取、
`regex::Regex::{new,is_match,captures_iter}`、`ByteRange::parse`；
`TransactionState::lookup_geo` 仅无数据库的提前返回。以上均未修改且为安全 Rust。
第三方 PCRE2 FFI 经既有安全 API 间接使用。项目 libinjection FFI
`detector::{detect_sqli,detect_xss}` 与 C ABI 未执行，相关操作符仍排除。
无项目自写 unsafe/FFI 对象或 unsafe impl 受影响。原生工厂/init/evaluate、上下文/
事务/规则析构和 TX 查询仍是仅验证 C++ 对未变库的调用，增加名称/本地资源路径
不构成 Rust FFI 包装。这是对象清单而非安全证明，独立审查须复核。
所有 Gap 保持开放，等待独立复验和适用生产修复。

全部既有及新增 Python 回归另实测 **61 条通过、无跳过**，启用真实转换客户端，
证据 `b7382d29-d09b-4d4b-963f-0984f0dee59a`。首次执行发现基线 Cargo
多可执行程序选择不明确（10 失败、一错误；证据
`2621eb10-15b1-4f85-837e-d804e154455b`）。包配置现明确默认选择历史
`modsec-unit-replay`，保留两个程序入口与全部断言。该清单命令选择修复不增加
依赖或 unsafe 范围，详见 `UNIT-RESIDUAL-ADAPTATION-001.md`。
