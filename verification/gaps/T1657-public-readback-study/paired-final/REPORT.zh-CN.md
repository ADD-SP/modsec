# T-1674 参与设计配对证据（非独立复验）

真实运行未经修改的原生 v3.0.17 与两个 Rust 版本：任务基线
6c277fb9a71819e3cc820b8a91dbf206b28a1928 和指定精确检查点
ffd7ca134e3187fca7e99137a0346541156cbfda。已核实独立工作树 HEAD 和祖先关系。
没有修改产品或 GitHub；作者 agent-3996 负责永久回归和 §5.5。

共 54 个按固定顺序执行的新事务（18 种头布局 × marigold/pear/cherry）。
双方读取相同物理规则/输入文件；规则仅 pass/log。仅晚附加响应头，不研究早附加。
GET /palette、Host local.invalid、空请求体、200 HTTP/1.1；实际消息确认原生
processURI 的 URI/方法/版本顺序。无网络流量、干预查询、安全测试或插桩。

最终客户端均编译及运行成功。所有阶段原生返回 1，Rust 返回 Continue。
比较不只看标量：比较有序规则 ID、消息、展开 logdata、提交及第四阶段保留字节。
基线和指定检查点均只有 27/54 完全一致，但不一致的具体表现发生变化：

- 带空格/制表符的 saffron：原生不保留体且不执行第四阶段；基线保留并执行；
  指定检查点仍错误保留体，仅停止第四阶段，第五阶段 RESPONSE_BODY 仍有水果。
- violet→saffron：原生保留并执行第四阶段；两个 Rust 版本显式提交路径均未保留且跳过。
- saffron→空值（或 violet/indigo）：原生为空且跳过；基线保留并执行；检查点保留但跳过。
- 空值/indigo→saffron：原生保留并执行，Rust 不保留且跳过。
- 正常 saffron/indigo、空字段、缺省、首分号、大小写、后续新事务控制一致。
  三种体标签都复现。comparison.json 保留逐例三/四/五阶段标量、体及后续 TX 效果。

检查点仅修复 process_response_body 的末字段/不修剪逻辑；显式 submit_response_body
调用的 response_body_is_selected 仍取首字段并修剪，导致保留体和选择标志错误。
已直接报告作者并请求修复；未代写产品补丁。规则列表首匹配与有效标量保持区分。
Rust 保存有序原始头、标量、TX 宿主读取；原生通过公开体读取和消息记录核对。

§6.4 范围清单：安全函数 process_response_body；间接调用链包括 submit_response_body、
response_body_is_selected、选择标志/体快照、process_logging、保留体和变量/TX 读取。
call-sites.txt 列出调用点。选择变化可能使正常 phase-4 规则求值新可达，并依赖规则到达
detector.rs 检测器 FFI 和 variables.rs header-index FFI，故间接受影响对象清单不能视为空。
当前 PR 讨论 #7763531552 提供 detector SQLi 路径有限证据，#7763428070 提供 header-index
路径证据；未证明覆盖所有潜在可达对象，包括 XSS detector 路径。此报告不是全面安全结论；
未覆盖对象仍须独立 §6.4 评估。

适配初始错误均如实保留：额外 &RESPONSE_CONTENT_TYPE 计数规则显式 Unsupported；
点式 RESPONSE_HEADERS.Content-Type 宏显式 InvalidMacro。通用比较改为受支持的头字段
规则及 MATCHED_VAR，未修改产品、未静默接受、不计失败尝试为通过。未修改或声称覆盖 #860。
未运行工作区测试、Clippy、格式化、永久测试、随机验证、官方全集或验收。

reproduce.sh 以 C++17/pkg-config 和 cargo run --locked 构建，Rust 各版本使用独立目标目录，
非离线 Cargo 解析。包内只有来源、规则、输入、锁文件、脚本、日志和规范化结果，无二进制、
编译目录或 .git。环境、版本、链接及原始归档哈希已保存；相关原生源码/头文件与官方包一致，
但不声称完成源码到已安装二进制的可重现构建证明。许可证/来源及公告检查仅使用本地官方
发布说明中的已发布公告编号和 registry 清单，非实时完整公告审计。未新增依赖或进行版本
年龄准入；未运行也不要求 cargo audit/deny。英文报告提供完整命令、边界及逐项细节。

## 最终修正版本实测

固定后台任务 job-0000000000002799 在实际 HEAD
`d51ba29276193bb79e4a5955993bed7b2937893d` 构建同一 Rust 临时示例，
已核实基线祖先关系；命令为独立目标目录、`RUSTFLAGS="-D warnings"`
及 `cargo run --locked -p modsec --example t1674_pair`。
此前原生/基线/指定旧检查点的原始证据原样复用，没有重复执行原生，
也不声称独立复验。上文 27/54 差异属于历史版本，不是最终修正结果。

最终 **54/54 完全一致**：有序规则 ID、消息、展开 logdata，三/四/五阶段
标量、体与后续 TX 效果，以及提交后和第四阶段后的公开保留字节。
全部阶段原生返回 1、Rust 返回 Continue；类型化提交成功且长度与实际保留体一致。
check-returns.py 逐版本验证 54 条阶段记录及每个 Rust 版本 270 次成功宿主查询。
Ok(None) 是合法缺省 TX 值，不是错误；初次检查器误将其当失败，已修正并重跑。
返回值规范化单独保存于 returns-normalized.json；并未用返回成功替代状态/体比较。
宿主原始有序头、标量、TX 保留于 fixed.out，未冒充原生同构宿主 API。

最终两个选择路径均改为末 Content-Type 字段且不修剪分号前空白。
fixed-product.diff、fixed-call-sites.txt 和 fixed-unsafe-inventory.txt 保存最终
差异和调用范围。没有直接修改 unsafe 代码，但 phase-4 可间接到达既有 detector 和
header-index FFI。上引当前 head 证据范围有限，未覆盖所有潜在可达 detector 对象；
仍需对未覆盖的受影响对象提供独立 §6.4 报告。
未修改产品、永久回归或 GitHub；作者仍负责永久中英文 §5.5、回归及测试。
本轮仅构建/运行与证据后处理，未运行工作区测试、Clippy、格式化或随机验证。
结论仅限这些普通本地事务，不含早附加或未测 API；后续控制事务使用 marigold、
pear、cherry 三种标签，不是随机覆盖。reproduce.sh 已纳入全部三个 Rust 版本。
