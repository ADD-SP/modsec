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
最终实现 `c5fedece583d375b8e41b1e7cbb9c443d1a7b369`：受影响库/phase1
测试通过（325+120），all-target Clippy -D warnings 通过，clean=true 容器
锁定离线构建通过（无预热/共享 sccache，仅复制本地 registry 缓存及索引）。
对应原始日志 artifact 及完整命令见英文版。最初 Clippy 因 NUL 测试字面量歧义失败，
改为等价十六进制转义后复测通过。最初干净构建缺少缓存，补本地缓存后离线通过。
旧任务 job-0000000000004807 工作区、§2.1、fmt 通过但 Clippy=101，
其汇总退出状态误导，不作为全通过证据。最终代码的工作区、§2.1、fmt
由 job-0000000000004811 在代码版本
`c5fedece583d375b8e41b1e7cbb9c443d1a7b369` 重跑，三项均 PASS、退出 0。
命令分别为 `cargo test --workspace --locked --offline`、
`cargo run -p modsec --example three_transactions --locked --offline`、
`cargo +nightly fmt --all -- --check`。
原始工作区证据 `c9d2a80c-9f64-4e10-99b4-fc9fd7972785`；
示例 `0e4f25be-fd75-404a-9781-6bf1f4483054` 显示 GET Continue、
POST Deny 403 / rule 1001、GET Continue；fmt 空输出证据
`b9103ab9-4c28-4fd8-b35f-36eb5e2fa5c5`；版本与退出状态汇总
`ce4f3e1e-77ee-461b-9f0d-708340451fd8`。
后续提交仅更改证据文档，因此复用相同代码与配置结果，不声称重新执行。

## 否定校验捕获回归

negated.cpp 独立公开 API 客户端，保存原始 stdout/stderr；编译命令与 native.cpp
相同，只替换文件名。16 组覆盖四操作符、正负输入、捕获开关，原版全部符合控制。
先置 TX.0=seed，后续 TX 规则区分捕获 411、正常动作 412、旧值 413。
基线 d22d2a9ce7a9375ea74fbce1f2781d7fb87a53da 对微小合成 18 的否定
verifyCC+capture 返回 413，原版 411；negated-before.log 永久回归保存失败，
negated-after.log 保存修复后通过。复现：cargo test -p modsec --test phase1
negated_checksums_publish --locked。
根因：捕获延迟到整条规则匹配后，否定分支丢弃正向捕获。公共正则操作数边界
现对校验操作符在否定/链判定前发布 TX.0，普通 @rx 策略不变；无匹配或无 capture
保留旧值。回归还检查 TX.1 保留及事务隔离。全部目标/链/multiMatch 组合仍 HELD，
不宣称共享求值完整一致。

## §6.4 清单

直接新增或修改的项目 unsafe 对象：无。间接受影响的项目 unsafe 对象：未发现。
检测器 detect_sqli/detect_xss 及本地 ABI 不在此调用路径，契约和输入不变。
间接外部 FFI：new_verification / new_verify_cc → pcre2 RegexBuilder 构建/JIT；
verification_capture → capture_locations、captures_read_at、CaptureLocations get/len。
已有 is_match_raw、captures、with_pattern 路由此策略。PCRE2 分配、编译、匹配、
偏移、共享/克隆/析构由未修改的依赖负责。改变的是安全调用模式，不是原始指针或
契约；此路径无项目自写 unsafe Send/Sync impl。专职 Safety 的适用性及独立报告
交 Driver/Merger 核对，普通测试不可替代。其余未修改 FFI 不属本范围。

## 未完成 / HELD

错误正则准入差异已由下述增量修复；
未执行原版错误模式，也不推测结果。捕获组回看偏移不前进时 Rust 终止循环，
该类兼容性 HELD。PCRE1、正则资源错误、完整日志及偏移消息、全部规则动作链目标
组合、独立对照、覆盖率及独立 Safety 均 HELD。不宣称完整兼容或任何随机数量。

## 审查增量：错误模式准入

代码提交 `554305b906996bfeae460b543471973691c584d6`，前一版本
`de8115bd27bc4104eed2cbba701d492625105977`。确认审查问题 1：
SSN/CPF/SVNR 构造器不检查 Utils::Regex 编译结果，verifyCC::init 则检查。
现三操作符保留已编译模式或编译错误，一般性允许加载错误模式，不替换模式，
不按规则编号或输入分支。公开 Regex 构造器、rx、CC 仍拒绝编译错误。
Rust 求值会返回保留的结构化错误；这仅为保护策略，不代表原版执行结果或兼容。

复现命令同英文版。admission.cpp/stdout/stderr 保存 35 条完整规则及结果，
仅加载，不执行原版错误模式。原版 v3.0.17 / PCRE2 10.46 退出 0：
三操作符接受四种错误模式，CC/rx 拒绝；五操作符均拒绝缺失参数。
首次自建客户端错误地假设 rx 接受缺失参数，退出 1；依据原始实测仅修正
客户端断言，没有改动官方夹具。永久回归同时检查加载结果及 Rust 对普通、
空、单字节输入的结构化执行错误，不推测原版执行。
受影响测试通过：325 库 +121 phase1。clean=true 容器首次离线缺少
json-event-parser 缓存；仅复制本地 Cargo 包/索引/源码缓存（无编译产物），
再以锁定离线构建通过，版本同上；没有网络、预热或共享 sccache。

§6.2 无依赖/锁文件变化。§6.4 增量清单：Regex 内部改为 Result，
新增私有 compiled 访问器读取/克隆安全依赖错误；所有既有匹配入口经该访问器。
无项目 unsafe 对象新增或修改；间接外部编译/JIT/错误克隆、匹配、
克隆/共享及析构调用路径受影响，须由专职 Safety 在发布版本重核。
detector FFI 不由该家族调用，契约不变。独立 Safety 范围/结果仍 HELD。
新代码的工作区测试、§2.1、nightly fmt、受影响全目标 Clippy 待后续任务结果，
暂为 HELD；原版错误模式执行及其他既有排除范围继续 HELD，Gap 保持 OPEN/部分完成。
