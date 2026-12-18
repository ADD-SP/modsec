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
