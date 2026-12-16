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

## Rust 同文件回放及响应头前后范围

回放命令：

```sh
cargo test -p modsec --test request_count t1558_native_physical_configs_and_transactions_replay_on_rust --locked
```

测试加载完全相同的三份 `.conf`，并读取与公开原生 C++ 客户端相同的 `transactions.tsv` 和 `native-expected.tsv`。它逐项比较 24 个配置/事务行的公开 pass/log 消息 ID 顺序（命中和未命中），断言 `msg=pear`、`logdata=plum`，并在响应阶段将公开 `RESPONSE_HEADERS` 原始值/数量及 `RESPONSE_HEADERS_NAMES` 与共享 TSV 每行提供的响应头键值逐项比较（包括重复项和空值）。这是具名宿主读回；不表示原生 ModSecurity 提供等价的 Rust 宿主 API。C++ 客户端另用原生公开计数/值读取器读取具名响应集合，见 `native-response.txt`、`response.conf` 及 TSV/检查器。原生输出与 Rust 断言使用完全相同的响应夹具行；此定向 Rust 回放是作者证据，非独立验证。

历史范围须区分：本 PR 之前 Rust readback selector 不支持响应头集合。保存的 `rust-results/before.txt` 来自先前 T-1558 守卫修复测试：恢复旧 `compile.rs` 后，共享夹具回放在配置加载时因 `request header count supports numeric and ordinary string operators` 失败，因此**没有**测量任何 Rust 响应头读回。修复前的响应对照不可用，不代表零值或成功对照。`rust-results/after.txt` 记录的是较早回放的 pass/log/参数结果；本 PR 已扩展同一测试，在当前 head 直接断言具名响应头数量、值和名称。请在 PR head 上重跑上述命令以执行这些断言。PR head 终端输出保存在 `rust-results/pr-head-response-readback.txt`。因此历史文件不声称包含新增功能的回放输出。

测量范围仅限所列字面 fruit/empty/absent 键、普通 pass/log 夹具、响应阶段、具体输入行及公开 API，不外推到其他选择器、转换、执行顺序或所有 ModSecurity 行为。宿主读回保留输入头顺序；不声称求值器顺序相同。无插桩、无流量。
