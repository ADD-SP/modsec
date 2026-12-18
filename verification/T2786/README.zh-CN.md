# T-2786 — 剩余校验操作符

基线 `da3a5173b552570f4a17e6f3c827643c5d0917cb`（含 #1324）。
实测实现 `20612c0374249a0f5a9be4da88c1a12fc9ada5a8`。

实现固定正则参数、大小写无关的 verifySSN、verifyCPF、verifySVNR，
复用已有编译正则求值路径，不改变公共 API。与 verifyCC 不同，逐字节后缀
重新作为完整输入（不含最后单字节后缀）；按原版 searchAll 的完整匹配及捕获组
逆序选择首个通过校验的候选，仅写 TX.0。下一次搜索从最后捕获组结尾开始；
空候选终止该后缀搜索。保留已有否定、转换及事务隔离行为，参数不作动态替换。

SSN 要求恰好九个 ASCII 数字，排除全等、全递增、零字段、666 及 >=740 区号。
CPF 使用 NUL 前最先十一位数字和两轮模 11 校验；SVNR 使用最先十位数字及
加权校验。原版 SVNR 黑名单循环未检查全八及全九项，两者校验通过，故保留接受。
忽略格式字符。无依赖或锁文件变更（§6.2）；生产仅使用安全 pcre2 接口，
不调用 libmodsecurity。

## 证据及复现

全部数据为本地构造的虚构非个人字符串，无查询、服务、流量、官方用例修改或插桩。
`native.cpp` 仅使用未修改的 v3.0.17 公共 API，具有已知答案的正负控制；
记录加载、URI、请求头返回值及干预，通过后续 TX 规则观察捕获。
原始输出为 `native.stdout`、`native.stderr`，退出状态 0。错误正则仅加载，不执行。
`environment.txt` 仅记录白名单环境信息、原版版本及压缩包 SHA-256。
英文同目录文档给出完整复现命令。

`affected.log` 在上述实现提交通过库及 phase1 测试（325 + 119），沿用 Cargo 配置。
覆盖正常、边界、错误、空输入/参数、错误校验、字段约束、重复值、捕获选择、
事务复用；NUL/非 UTF-8 组件测试仅为 Rust 自测，不宣称原版兼容。
独立记录的工作区测试、§2.1 示例、nightly fmt、all-target Clippy
由 `job-0000000000004807` 执行：**HELD，等待结果**。
clean=true 容器对相同提交执行锁定构建，无预热及共享 sccache：**HELD，等待结果**。

## §6.4 清单

直接新增或修改的项目 unsafe 对象：无。间接受影响的项目 unsafe 对象：未发现。
检测器 detect_sqli/detect_xss 及本地 ABI 不在此调用路径，契约和输入不变。
间接外部 FFI：new_verification → new_verify_cc → pcre2 RegexBuilder 构建/JIT；
verification_capture → capture_locations、captures_read_at、CaptureLocations get/len。
已有 is_match_raw、captures、with_pattern 路由此策略。PCRE2 分配、编译、匹配、
偏移、共享/克隆/析构由未修改的依赖负责。改变的是安全调用模式，不是原始指针或
契约；此路径无项目自写 unsafe Send/Sync impl。专职 Safety 的适用性及独立报告
交 Driver/Merger 核对，普通测试不可替代。其余未修改 FFI 不属本范围。

## 未完成 / HELD

原版接受三种操作符的错误正则 `(`，Rust 返回结构化加载错误，此差异继续 OPEN，
未执行原版错误模式，也不推测结果。捕获组回看偏移不前进时 Rust 终止循环，
该类兼容性 HELD。PCRE1、正则资源错误、完整日志及偏移消息、全部规则动作链目标
组合、独立对照、覆盖率及独立 Safety 均 HELD。不宣称完整兼容或任何随机数量。
