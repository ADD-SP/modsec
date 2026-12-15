# 依赖与 PCRE2 审计

本组件使用 `pcre2` 0.2.11（`pcre2-sys` 0.2.10），由工作区锁文件固定。生产代码仅依赖高级封装 crate；本工作区没有直接 FFI 或 `unsafe` 块。`pcre2-sys` 提供原生边界：可通过 `pkg-config` 查找 PCRE2，并使用 `cc` 支持捆绑构建路径。因此构建需要兼容的 PCRE2 开发环境，或该 sys crate 所支持的原生构建工具。调用为同步方式，不需要异步运行时。

`pcre2::bytes::Regex` 编译可复用的字节模式。私有 matcher 接受字节切片，传播编译/搜索错误（包括引擎限制），并返回相对于原始 subject 的可选捕获字节范围；未匹配组为 `None`。调用方使用范围时必须保证 subject 仍有效。编译代码由封装对象持有，并在 Rust 生命周期结束时释放。封装编译表达式可用于共享规则集；每次匹配状态由依赖内部管理。不要直接添加原生句柄，也不要声称超出封装 API 文档的线程保证。匹配错误必须作为错误传播，不能当作未匹配处理。

规则集携带不可变 PCRE 限制。`SecPcreMatchLimit` 默认 1000，并在编译静态表达式时通过 PCRE2 `(*LIMIT_MATCH=...)` 模式选项生效。零、格式错误以及超过 10,000,000 的值会被拒绝；后者无法由此后端执行。`SecPcreMatchLimitRecursion` 会验证正整数，但不影响运行时：原生 v3.0.17 验证此设置后忽略它。此后端未暴露应用于动态编译表达式或提高限制所需的 PCRE2 match-context setter。不要将此行为视为完全兼容 ModSecurity 限制。捕获、编译错误和匹配错误仍经安全封装传递。

## 可选 CRS 编译自测

针对未修改的固定版本检出运行：`MODSEC_CRS_ROOT=/opt/owasp-crs-4.31.0 cargo test -p modsec --test crs_regex_compile --locked -- --nocapture`。测试使用生成的 SecRule 语法解析器识别 `@rx` 声明，仅编译静态模式。它将静态编译成功、失败与跳过的动态宏模式分别统计；不匹配 subject、不提供攻击样本，也不代表完整 CRS 加载/兼容性。仅扫描 `rules` 下 `.conf` 文件中支持的逻辑 SecRule 形式；其他语法形态（包括其他文件位置）未覆盖。固定 CRS 实测结果为静态成功 335、错误 0、动态跳过 0。此测试在常规测试套件中标记为 ignored；使用 `-- --ignored` 运行，若未设置 `MODSEC_CRS_ROOT` 会明确失败。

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

完整固定版 `crates/modsec/tests/data/modsecurity.conf-recommended` 样本可完成词法分析，并解析全部 31 条活动语句（`cargo test -p modsec --test recommended_config_syntax --locked -- --ignored --nocapture`）。另行进行的仅加载探测调用 `Engine.load(include_str!(...))`，在第 247 行 `SecAuditLogParts ABIJDEFHZ` 返回 `LoadError`（`invalid or unsupported directive syntax`），此时此前阻塞的存储/状态指令已通过。这记录已知加载范围限制，不代表完整推荐配置加载成功；未执行事务。

## REQUEST-920 加载前沿与 FILES_COMBINED_SIZE

加入从已解析 multipart 文件内容字节长度计算数值型 `FILES_COMBINED_SIZE` 后，完整公开加载诊断 `public_loader_smoke_for_intact_setup_and_lexically_included_rules` 通过：完整 setup + `REQUEST-920-PROTOCOL-ENFORCEMENT.conf` 可加载。更广泛的完整 setup + 词法展开 `rules/*.conf` 首次在 `rules/REQUEST-941-APPLICATION-ATTACK-XSS.conf` 第 83 行因 `unsupported operator` 被拒绝。单独 REQUEST-920 文件仍有较早的 setup/action 不支持诊断；这里的结果专指 combined setup + REQUEST-920 加载。该检查仅加载规则，未运行 CRS 事务。作为有限的无害对照，未修改的公开 ModSecurity v3.0.17 运行 `cd /opt/modsecurity-3.0.17/test && ./.libs/regression_tests test-cases/regression/variable-FILES_COMBINED_SIZE.json` 并通过；该夹具预期 `FILES_COMBINED_SIZE` 为 70。公开 Rust API 测试使用相同的普通文件内容，匹配数值规则 `@eq 70`；还验证纯文本表单的值为零、畸形请求体报错及事务隔离。这仅比较该定向数值，不表示 multipart 广泛兼容。未发送外部流量或使用安全样本。

## 防御性检测操作符

`@detectSQLi` 和 `@detectXSS` 将转换后的 subject 交给生产运行时依赖 `libinjectionrs` 0.1.1 的字节切片 API，只使用其布尔检测结果。它是独立的纯 Rust 移植（仓库 `https://github.com/saarw/libinjectionrs`；crate 元数据记录源代码修订 `a43ca33fc7d05c55e91d5ea6b11d9cea81757b0b`）；registry checksum 为 `b35e2042f461acc92e23665eaecdee7a403e08d7aaa41935dd6cd66c84209be1`，发布时间为 2025-09-03T14:34:24Z。crate 元数据声明 BSD-3-Clause，但发布包不含许可文本；下游再分发者必须从上游源码分发保留 BSD-3-Clause 通知。其清单 lint 禁止 unsafe，且不使用 FFI。工作区锁文件新增的依赖（包括被引入的构建/开发依赖）均固定在超过 336 小时的版本；本次依赖发布时间审计已执行。

选型矩阵（判断范围仅限本地 API、元数据及构建检查）：

| 方案 | 兼容性与生命周期 | 准入/构建发现 | 决策 |
|---|---|---|---|
| `libinjectionrs` 0.1.1 纯 Rust | 接受任意字节；无状态 SQLi/XSS 顶层检测返回 bool，满足此操作符输出需求。不持有原生句柄，也无需调用方管理生命周期。 | BSD-3-Clause、crate checksum 和嵌入 VCS 修订如上。README 声称通过差分测试，但也说明代码由 AI 翻译且审阅有限；成熟度和广泛等价性尚未证实。 | 当前选用为较合适的字节安全、非 FFI 方案；仍需独立审查和语义比较。 |
| `barbacane-libinjection` 0.1.4 纯 Rust | 同样提供字节 API 和布尔结果。 | BSD-3-Clause；crates.io 显示发布时间为 2026-12-13，在评估时未满强制 336 小时，因此目前不合格（并非兼容性问题）。 | 暂不选；满足发布时间后可重新评估。 |
| `libinjection` 0.3.8 FFI binding | 提供上游 C 后端封装；语义可能更接近，但 ABI/构建生命周期需要额外封装审查。 | 构建脚本在构建期间 `git clone` 固定上游 commit，并运行 autotools/make/bindgen，违反产品构建期间禁止下载约束。 | 不采用该 crate 发行包；单独固定、提供、可复现的源码构建仍是后续可选 FFI 路径。 |
| 随附 ModSecurity 归档中的 `others/libinjection` | 含 C 字节+长度 API，但归档本身是 ModSecurity 发行版。 | 尚待核验独立上游源码边界、再分发通知和 checksum；不得复制 ModSecurity adapter 或私有二进制。 | 在独立源码边界核验前不采用。 |

本集成不宣称完整 libinjection 或 CRS 等价。运行时检测没有错误通道；空和无效字节切片直接传给后端，不会被悄悄转成 UTF-8。普通水果标签控制仅覆盖布尔路径及规则取反。未使用对抗性检测字符串或实时流量。此有限的依赖选型审核不声称已完成已知漏洞公告检索。

## 检测操作符加载前沿

在配置的完整 CRS v4.31.0 树中，完整 setup 与词法规则包含通过公开引擎加载 `REQUEST-941-APPLICATION-ATTACK-XSS.conf:83` 的 `@detectXSS`，以及 `REQUEST-942-APPLICATION-ATTACK-SQLI.conf:46` 的 `@detectSQLi`。仅加载诊断继续至 `REQUEST-949-BLOCKING-EVALUATION.conf:222`，此处当前首个错误为动作列表格式错误。这并不表示完整 CRS 加载，未执行 CRS 事务。测试断言该新前沿，以便后续加载变化明确可见。
