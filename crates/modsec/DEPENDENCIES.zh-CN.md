# 依赖与 PCRE2 审计

本组件使用 `pcre2` 0.2.11（`pcre2-sys` 0.2.10），由工作区锁文件固定。`pcre2` 是正则匹配所用的高级生产依赖，其 `pcre2-sys` 依赖提供 PCRE2 原生边界。项目自有的 PCRE2 Rust 封装使用安全的 `pcre2` API，不直接调用 PCRE2 FFI。另有项目自有的 FFI 边界供防御性 `@detectSQLi` 和 `@detectXSS` 操作符调用独立上游 libinjection；详见下文“防御性检测操作符”。PCRE2 构建需要兼容的开发环境，或 `pcre2-sys` 支持的原生构建工具。调用为同步方式，不需要异步运行时。

`pcre2::bytes::Regex` 编译可复用的字节模式。私有 matcher 接受字节切片，传播编译/搜索错误（包括引擎限制），并返回相对于原始 subject 的可选捕获字节范围；未匹配组为 `None`。调用方使用范围时必须保证 subject 仍有效。编译代码由封装对象持有，并在 Rust 生命周期结束时释放。封装编译表达式可用于共享规则集；每次匹配状态由依赖内部管理。不要直接添加原生句柄，也不要声称超出封装 API 文档的线程保证。匹配错误必须作为错误传播，不能当作未匹配处理。

规则集携带不可变 PCRE 限制。`SecPcreMatchLimit` 默认 1000，接受从零到 `u32::MAX` 的原版无符号十进制配置，包括前导零及 ASCII 大小写不敏感的指令名。零选择后端默认值（不注入模式限额）。非零策略保留在静态及宏展开后的操作符表达式中，通过 PCRE2 的 `(*LIMIT_MATCH=...)` 模式选项传递。带限额的编译与原版 v3.0.17 一样尝试 JIT；安全依赖在 JIT 不可用时回退至解释器。两种后端即使对于普通短输入也可能有不同的限额计数方式。`RuleSet::pcre_match_limit()` 提供请求配置。**剩余运行时限制：**模式选项无法提高后端默认 match-context 上限（此镜像中为 10,000,000）；完全实施更大的请求值仍需此依赖未暴露的 match-context setter。对于超过 `i32::MAX` 的值，注入选项使用 `i32::MAX`，以避开 PCRE2 在 `u32::MAX` 附近的保守十进制模式解析器；后端默认上限仍然占主导。保留精确请求值，但不表示已完全实施。展开操作数保留原表达式的规则集策略。`SecPcreMatchLimitRecursion` 验证无符号整数但没有运行时效果；本次变更不扩大或独立确认该指令的兼容范围。独立的 `regex::Regex::new` 保留既有解释器配置。捕获、编译错误和匹配错误仍经安全封装传递。这只是部分支持，不代表完整的限额及错误路径兼容；详见 `verification/gaps/PCRE-LIMIT-001.md`。

## 可选 CRS 编译自测

针对未修改的固定版本检出运行：`MODSEC_CRS_ROOT=/opt/owasp-crs-4.31.0 cargo test -p modsec --test opt_in_upstream_syntax --locked -- --nocapture`。测试使用生成的 SecRule 语法解析器识别 `@rx` 声明，仅编译静态模式。它将静态编译成功、失败与跳过的动态宏模式分别统计；不匹配 subject、不提供攻击样本，也不代表完整 CRS 加载/兼容性。仅扫描 `rules` 下 `.conf` 文件中支持的逻辑 SecRule 形式；其他语法形态（包括其他文件位置）未覆盖。固定 CRS 实测结果为静态成功 335、错误 0、动态跳过 0。此测试在常规测试套件中标记为 ignored；使用 `-- --ignored` 运行，若未设置 `MODSEC_CRS_ROOT` 会明确失败。

## 许可证义务

精确注册表清单中 `pcre2` 0.2.11 和 `pcre2-sys` 0.2.10 声明 `Unlicense OR MIT`（根据锁定 Cargo 注册表缓存中解包的 crates.io 源码核实）。这是 SPDX OR 表达式，可选择其一并遵守条款；应保留上游通知和适用许可文本。此处未审计全部传递依赖；完整依赖图检查应使用项目许可政策。

## 可复现的来源发布时间审计

策略要求从 crate 版本发布时间起严格超过 336 小时；不能使用更新时间、下载时间或本地缓存时间。对 `Cargo.lock` 中每个 registry 包/版本查询 crates.io 公共版本 API，例如：

```sh
curl -fsSL https://crates.io/api/v1/crates/pcre2/0.2.11 | jq -r '.version.created_at'
```

审计时间为 2026-12-14 UTC。对锁文件中的每个 registry 包/版本查询 crates.io 精确版本 API，发布时间均超过 336 小时，API checksum 与锁文件一致。英文版列出完整包、版本、时间和 checksum 清单。原有问题通过 `cc 1.2.40`、`find-msvc-tools 0.1.5` 和 `jobserver 0.1.32` 解决；旧 jobserver 依赖图不再包含 `getrandom`。`cargo test --workspace --locked` 通过（8 项）。锁文件变化后须重新审计。

### SecTmpDir、SecDataDir 与 SecStatusEngine（v3.0.17）

v3.0.17 解析器识别这三条指令，但其解析动作有意为空：不支持临时目录存储，数据目录设置不生效，且不支持状态遥测。公开原生 `RulesSet::load` 对照仅使用合成的 `/tmp/kon-inert` 标签，并设置 `SecAuditEngine Off`；未访问或创建目录，未执行事务、遥测、网络请求，也未使用配置目标。在本机 `pkg-config modsecurity` 3.0.17 库上，`SecTmpDir /tmp/kon-inert`、含空格的引号操作数及额外 token、对应 `SecDataDir` 写法，以及 `SecStatusEngine On`、`Off`、`Detailed` 均加载成功；重复项也成功。缺少操作数和未知指令会被拒绝。Rust 为这种有意不生效的兼容行为保留加载接受：这些已识别选项要求有非空尾随文本，但不访问外部资源、不影响运行时；未知指令仍报错。此行为不代表验证真实路径，也不强制状态值仅限布尔值。原生 v3.0.17 公开加载接口还会拒绝未闭合引号及引号操作数后紧接杂字符；Rust 通过生成的操作数 token 语法拒绝这些畸形形式，同时保留已识别选项的宽松兼容语义。

## 推荐配置仅加载检查

完整固定版 `crates/modsec/tests/data/modsecurity.conf-recommended` 样本可完成词法分析，并解析全部 31 条活动语句（`cargo test -p modsec --test opt_in_upstream_syntax --locked -- --ignored --nocapture`）。另行进行的仅加载探测调用 `Engine.load(include_str!(...))`，在第 247 行 `SecAuditLogParts ABIJDEFHZ` 返回 `LoadError`（`invalid or unsupported directive syntax`），此时此前阻塞的存储/状态指令已通过。这记录已知加载范围限制，不代表完整推荐配置加载成功；未执行事务。

## REQUEST-920 加载前沿与 FILES_COMBINED_SIZE

加入从已解析 multipart 文件内容字节长度计算数值型 `FILES_COMBINED_SIZE` 后，完整公开加载诊断 `public_loader_smoke_for_intact_setup_and_lexically_included_rules` 通过：完整 setup + `REQUEST-920-PROTOCOL-ENFORCEMENT.conf` 可加载。更广泛的完整 setup + 词法展开 `rules/*.conf` 首次在 `rules/REQUEST-941-APPLICATION-ATTACK-XSS.conf` 第 83 行因 `unsupported operator` 被拒绝。单独 REQUEST-920 文件仍有较早的 setup/action 不支持诊断；这里的结果专指 combined setup + REQUEST-920 加载。该检查仅加载规则，未运行 CRS 事务。作为有限的无害对照，未修改的公开 ModSecurity v3.0.17 运行 `cd /opt/modsecurity-3.0.17/test && ./.libs/regression_tests test-cases/regression/variable-FILES_COMBINED_SIZE.json` 并通过；该夹具预期 `FILES_COMBINED_SIZE` 为 70。公开 Rust API 测试使用相同的普通文件内容，匹配数值规则 `@eq 70`；还验证纯文本表单的值为零、畸形请求体报错及事务隔离。这仅比较该定向数值，不表示 multipart 广泛兼容。未发送外部流量或使用安全样本。

## 防御性检测操作符

`@detectSQLi` 和 `@detectXSS` 使用小型项目自写 Rust FFI 封装，调用独立 vendored 的上游 libinjection v4.0.3。完整来源身份、精确文件边界、校验和、许可及已知公告元数据记录在 `vendor/libinjection/ORIGIN.md`。源码独立于 ModSecurity；不链接 libmodsecurity API、源码或二进制。项目将转换后的 subject 作为指针+长度字节切片传入，仅读取 C 布尔结果；SQLi 指纹输出缓冲区为局部变量并丢弃。空切片以存活的一个字节作为 backing storage，长度为零。后端不保留 Rust 指针，状态为每次调用局部创建。原生错误会转为事务错误而非未匹配。

选型矩阵（判断范围仅限本地 API、元数据及构建检查）：

| 方案 | 兼容性与生命周期 | 准入/构建发现 | 决策 |
|---|---|---|---|
| 独立 libinjection v4.0.3 源码 | C 长度限定 API；状态按调用创建，不保留 Rust 指针。ABI 类型为 `char*`、`size_t`、`enum injection_result_t`，封装映射为指针、`usize` 和 C 整数返回表示。 | 上游 tag/commit/tree 及全部十个分发文件的哈希已核验；包含 BSD-3-Clause COPYING。GHSA-r97g-xfh2-h3jj 列出 <=4.0.2 受影响、4.0.3 已修复。本地用 C compiler 和 `cc` 构建，产品构建无下载/安装。 | 选用：已识别独立上游的修复版本和字节 API 符合准入要求；仍必须有两名独立 FFI Reviewer 和 Safety 证据。 |
| `libinjection` 0.3.8 FFI binding | 上游 C 接口相近，但 wrapper 生命周期由生成代码管理。 | 构建脚本期间运行固定 commit 的 `git clone`、autotools/make/bindgen，违反构建期间禁止下载。 | 不采用该发行包，非 API 不兼容。 |
| `libinjectionrs` 0.1.1 纯 Rust | 字节切片 bool API；crate 层无 unsafe/ABI。 | BSD-3-Clause 元数据，但包缺许可文本；README 描述其为 AI 翻译、审阅有限的移植。`cargo audit` 发现 serde_json 构建依赖的三项公告（RUSTSEC-2026-0650、-0649、-0659）；该候选已从产品锁文件移除。 | 不选；成熟度/等价性证据和公告风险使已修复的上游源码更优。 |
| `barbacane-libinjection` 0.1.4 纯 Rust | 相似的字节布尔 API。 | BSD-3-Clause；发布时间 2026-12-13，评估时未满 336 小时，尚不合格。 | 不选；不代表兼容性不适配。 |
| 附录 A 归档的 libinjection v4.0.0 子树 | 已独立核验上游 commit/tree 源及归档字节。 | BSD-3-Clause；GHSA-r97g-xfh2-h3jj 列出 <=4.0.2 受影响。 | 不选，优先使用已修复的 v4.0.3。这不是源码可行性阻塞。 |

本集成不宣称完整 CRS 等价。上游 `injection_result_t` 有 false、true 和 error，封装将后端错误保留为事务错误。普通水果标签、空/二进制 subject 和规则取反控制在不使用对抗性检测样本的情况下覆盖适配器；未发送实时流量。公告检索范围仅限记录的 GHSA，不证明不存在其他公告。

## 检测操作符加载前沿

在配置的完整 CRS v4.31.0 树中，完整 setup 与词法规则包含通过公开引擎加载 `REQUEST-941-APPLICATION-ATTACK-XSS.conf:83` 的 `@detectXSS`，以及 `REQUEST-942-APPLICATION-ATTACK-SQLI.conf:46` 的 `@detectSQLi`。仅加载诊断继续至 `REQUEST-949-BLOCKING-EVALUATION.conf:222`，此处当前首个错误为动作列表格式错误。这并不表示完整 CRS 加载，未执行 CRS 事务。测试断言该新前沿，以便后续加载变化明确可见。

### 省略动作的链续接边界（v3.0.17）

使用已安装的 `pkg-config modsecurity` v3.0.17，通过公共 `RulesSet::load` 原始探针（`g++ probe.cpp $(pkg-config --cflags --libs modsecurity)`）加载以下无害普通夹具：

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:91,phase:1,pass,chain"
SecRule REQUEST_METHOD "@streq POST"
SecRule REQUEST_METHOD "@streq POST" "id:92,phase:1,pass"
```

原生结果：`-1`；第 4 行解析诊断为 `Expecting an action, got: SecRule REQUEST_METHOD ...`。将中间规则中省略的动作字段替换为显式引号空列表（`""`）则返回 `2`（接受）。没有后续 SecRule 的同一省略动作终端续接在 EOF 可接受，并保留正常继承链效果（见 `actionless_final_continuation_terminates_explicit_chain`）。进一步的公共原生只加载测量区分了边界：actionless continuation 后紧邻的下一物理行出现 SecRule 时拒绝；中间只有注释时也拒绝；若后面先有一个真正空白物理行，再出现规则，则接受。空行后跟注释也接受。continuation 行尾空格不构成空行，仍拒绝。完整 `REQUEST-949-BLOCKING-EVALUATION.conf` 在 actionless child 后恰有此空行分隔，原生加载成功（42，诊断为空）；本修复后 Rust `Engine.load_file` 也成功。因此语法区分的是省略动作后“立即”跟随规则与“先有空行”的情况；显式空动作仍有别。EOF 接受及继承链效果继续覆盖。范围为源 framing 到编译边界检查间的物理空行来源信息，保留生成式 SecRule 解析；不针对文件或规则硬编码。证据仅涉及加载，使用合成果实标签语法控制和提供的完整配置文件；未通过 CRS 执行事务。
# CXX 类型化头索引桥接准入（2026-12-17）

头索引投影使用精确版本 `cxx` 1.0.195（运行时）和 `cxx-build` 1.0.195
（构建时）；既有 `cc` 1.2.40 未变。CXX 用于以生成的类型化借用切片和自有结果
取代手写指针/长度传输；调用同步且仅在调用期间有效，不链接 libmodsecurity，
也不保留借用指针。准入锁文件新增 25 个注册表包版本，没有移除或升级版本；
T-2056 依赖准入证据（artifact `0f058abf-3140-448e-8fa1-7240b865afeb`）保留
完整精确版本、来源、校验和、发布时间、许可证及公告快照，包括仅特定目标和未激活
的锁文件条目。快照报告所有版本在记录的截止时间均已发布超过 336 小时，来源和
校验和与 crates.io 及 Cargo.lock 一致。公告扫描是有日期的元数据快照，不是安全证明。

仅 `foldhash` 0.2.0 需要额外许可证政策例外：CXX 强制依赖 `foldhash ^0.2`，其
许可证为 Zlib；它不是原生 zlib 库。`deny.toml` 中仅对该包和版本设置窄范围例外，
没有扩大通用许可列表。上游通知原文保存在 `THIRD-PARTY-NOTICES.txt`。不能仅凭政策
文件推断许可证义务已满足。


合并后的目标仍可按模块选择单项测试，例如 `cargo test -p modsec --test opt_in_upstream_syntax crs_startup_syntax::public_loader_smoke_for_intact_request_949`。默认运行只执行未忽略测试；显式执行被忽略测试须使用 `cargo test -p modsec --test opt_in_upstream_syntax -- --ignored <过滤器>`（不得对完整上游套件盲目启用）。
