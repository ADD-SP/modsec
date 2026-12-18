# 严格字节范围初始化证据（T-2982）

原始 `validateByteRange.json` 零基序号 1–3 不足以支持修改生产引擎。
v3.0.17 的初始化实际均失败；两端运行配置均拒绝空/`xxx` 参数。
官方 UNIT 忽略 `init` 返回值，然后读取构造时清零的表，实际结果为
true、true、false，原始断言均通过。序号 3 的 JSON NUL 经
`YAJL_GET_STRING` 的 C 字符串赋值截断为空，不是单字节 NUL。

本次 Rust 工具只调用严格的 `ByteRange::parse`，不调用现有的
`initialize_component`。拒绝后不求值；结果记为 null，原始断言记为未执行，
不伪造 false。原始输入、预期、有效字节、原始输出保存在
`evidence/observations.json`。历史投影证据及共享残余清单未修改。
这里只确认运行加载拒绝一致，不宣称 UNIT 布尔对照完整、历史注册可追溯、
全引擎兼容或 Gap 关闭。独立审查待完成。

## 重现与范围

仓库根目录执行：`bash verification/byte-range-init/reproduce.sh /tmp/range-check`。
只使用离线本地普通配置；脚本校验固定来源摘要；原生工具仅链接未经修改的
`/usr/local` 3.0.17，无插桩、钩子、外部请求或生产工具依赖。
六组正常/边界控制覆盖大写端点、范围外文本、全字节配置、空输入及单点；
三组错误覆盖 256、倒序及部分初始化失败；四组进程故障控制检查两端缺参数、
含引号参数均非零退出且无观测。失败规则不运行事务。
运行探针只观测加载及干预存在性，不涵盖完整日志、偏移或阶段返回值。
空参数原生报语法错误，Rust 报范围类型错误，两者均拒绝规则。
官方原版 runner 另运行整个该普通文件，共 8 项原始断言通过，非全套官方测试。

基线 `74115c2e6c7020791cda7ed72105c2ab9c880e89`；探针和实测绑定
`fdc987ff6241012ff52e3a0ee169ae050906383a`，后续只增加文档证据。
无引擎/依赖修改，不触发引擎干净构建或 §6.2 新依赖要求。
锁定依赖、离线、继承 Cargo 配置及目标 `-D warnings`。
Linux x86_64、rustc/Cargo 1.100.1、ModSecurity 3.0.17；重现脚本记录摘要。

## 检查与局限

上述 SHA：Rust 专项 KAT 1 项通过，引擎专项 2+1 项、§2.1 1 项通过，
现有 unit-replay 包测试通过（各目标数量见日志）。构建、C++ 警告即错误、
Clippy、nightly 格式检查分别通过。误用 `reusable` 筛选运行零测试，不计证据；
随后正确运行 §2.1 并存档。
`cargo llvm-cov --offline --locked -p modsec-unit-replay --bin byte-range-admission --summary-only`
测得该 Rust 探针 47/55 行（85.45%）。未覆盖 CLI 参数、错误及输出路径由
独立进程控制测试，但不归入覆盖率。未测引擎/全局或 Python/C++ 行覆盖率。

项目直接/间接受影响 unsafe 对象清单为空：只有验证客户端，未新增
unsafe/FFI 块或 impl，不改变生产路径、契约、生命周期或泛型不变量；
既有 Engine 原样调用，无新增可达生产 unsafe 行为。C++ 是既有基准的客户端，
不是生产 Rust FFI 封装。结构记录见
`verification/gaps/T-2982-BYTE-RANGE-INITIALIZATION.json`。
