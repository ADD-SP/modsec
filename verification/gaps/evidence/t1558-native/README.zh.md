# T-1558 原生计数字符串证据（参与设计，非独立审查）

## 离线复现
JSON 包把文件名映射到精确 UTF-8 内容。解包至同一目录，在该目录执行 environment.txt 中命令；只在临时隔离环境使用既有 /usr/local v3.0.17 编译 C++ 客户端，不保留二进制。输入明确为 transactions.tsv，配置为 args-get.conf、args-post.conf、response.conf。重跑应另存输出，保留原始结果。

客户端只调用未修改的公开 ModSecurity/RulesSet/Transaction API，读取公开保留消息的 m_rule.m_ruleId、m_message、m_data，并用公开 anchored collection resolve() 读回集合。无插桩、选择器过滤、正则、网络、阻断动作、intervention 调用或持久存储。processURI 参数顺序是 URI、方法、版本，安装头文件的参数名有误导。打印的阶段返回均为1，加载规则数为288、288、96；编译、三个执行和检查器分别退出0。

## 相同物理夹具与事务映射
每个配置独立完整，以 SecRuleEngine On、SecRequestBodyAccess On 开始，只用 pass,log,msg:'pear',logdata:'plum'。rules.tsv 记录每个 ID、选择器、操作符、阶段。六类参数/名称集合在阶段1和2、两类响应头/名称集合在阶段3，各测试整集合和 fruit/empty/absent 字面键。谓词为 @streq 0/1/2/10/02、@contains 0/1/2/10/9、!@streq 2、!@contains 1。

按 transactions.tsv 顺序，复用规则集、每行新建事务，保留末尾空列。GET：GET 方法及 get_uri，无头/体，执行阶段1。POST：POST /fruit，无查询，仅 Content-Type: application/x-www-form-urlencoded，使用 post_body 字节，阶段1/2。RESPONSE：GET /fruit，无请求头/体，阶段1/2后将 response_fields 按 & 和第一个 = 分割，逐项添加响应头（保留重复和空值），状态200、HTTP/1.1执行阶段3。不得隐式添加 Host 或响应头。空字段代表零条。事务覆盖零、单条、重复、十条 fruit、empty 键空值、plum 其他名称、显式空查询、最终新鲜零条。

## 实测结果
共672条规则接受加载、24个事务完成。check.py 对5376次规则求值核对完整有序命中ID，既断言成功也断言不命中，并要求所有消息/数据为 pear/plum。native-expected.tsv 保存精确有序ID；native-*.txt 保存阶段返回、消息和原始集合读回。只有读回 key=value 对排序，保留重复和空值；ID与消息顺序不变。默认 stderr 日志保留原生 unique ID，native-associations.tsv 将用例映射至实际原生 ID，不合并不同事务，不改写原始 stderr。检查器同时核对精确集合键值、重复次数、stderr日志ID与事务关联。

十条计数字节为10，匹配 @streq 10 和 @contains 1/0/10，不匹配 @streq 1 或 @streq 02。零匹配 exact0/contains0，不匹配 exact1/contains1。空值条目计1，缺失键计0；重复名称保留重数。阶段1的 ARGS_POST 和无查询阶段2的 ARGS_GET 均为零。复用规则集后最终新鲜零条不泄漏前次状态。

旧拒绝断言的谓词复现：&ARGS @streq 2 对应1558002，重复事务命中、单条/零不命中；&ARGS_NAMES @streq 1 对应1558145，单条命中、重复/零不命中。原生加载与执行均实测。原 Rust 测试使用 deny；本包保留谓词组合而刻意改用 pass/log，避免干预测试。作者应保留其他拒绝与独立覆盖，以更强成功和不命中断言替换，不能简单删除测试。

## 窄范围 Gap 与根因交接
建议 §5.5 范围是普通整集合/字面键参数和响应标签计数上的既有字节相等/子串谓词。原 Rust 拒绝断言及作者报告的 compile.rs 集合族守卫，与原生接受并执行的实测冲突；证据指向准入守卫过窄，而非新增数值算法。作者负责 Rust 前后结果、实际实现根因确认、仓库中英 Gap 和回归。

仅为有限合成离线证据，不是独立验证或完整兼容性证明。未覆盖正则、未知操作符、错误选择器、请求头/TX更改、数值比较扩展、非字面键、其他阶段、变换、宏、混合查询和表单、规则链、空操作符参数。既有未知/名称拒绝控制必须保留。禁止生产链接原生库。不声称 Rust 构建/测试/Clippy/fmt 结果，各项检查仍需分别记录命令、版本、配置、范围、结果。

## Rust 同文件回放

`cargo test -p modsec --test request_count t1558_native_physical_configs_and_transactions_replay_on_rust --locked`

测试直接加载此处完全相同的三份 `.conf` 文件，并读取相同的 `transactions.tsv` 与 `native-expected.tsv`。它对 24 个模式/用例逐项比较 Rust 公共消息 ID 顺序（命中与未命中），断言日志 `msg=pear`、`logdata=plum`，并读取 GET/POST 参数多重性。当前 Rust 公共回读选择器不暴露响应头集合，因此响应阶段只比较规则 ID 和日志。原编译族 guard 会拒绝 `&ARGS @streq 2`；窄范围开放两个操作符后回放通过。此为作者复现，非独立验证。

Rust 修复前后终端输出保存在 `rust-results/`。修复前运行临时替换为 `1853a6a^` 中保存的旧 `compile.rs`，相同文件回放在加载配置时报错 `request header count supports numeric and ordinary string operators`（预期的修复前失败）；随后恢复工作源码。发布后的窄范围 guard 下修复后回放 1/1 通过。两次使用相同 Rust 测试和夹具，均为作者测量。
