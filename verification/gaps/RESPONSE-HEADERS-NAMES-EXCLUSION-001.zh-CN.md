# RESPONSE-HEADERS-NAMES-EXCLUSION-001：保留编译后的选择器槽位

- 类别：功能回归／窄范围兼容性修正。
- 状态：已实现；本地原生 v3.0.17 与 Rust 定向检查通过；独立审查待进行。
- 范围：选择整个 `RESPONSE_HEADERS_NAMES` 集合并排除 `X-Omit` 后，对普通正向匹配进行验证。不改动规则移除指令、执行策略、策略设置、状态码、解析范围、检测设置或动作次数。
- 发现 SHA：`021e91f4322323232621ead4ead4be0bebe4078e`；修复检查点：`be5628d5f9b563dd684686c08e0166baa23faef3`。
- 夹具：`SecRule RESPONSE_HEADERS_NAMES|!RESPONSE_HEADERS_NAMES:X-Omit "@streq X-Fruit" "id:68101,phase:3,pass,log,msg:'fruit-name'"`；仅使用合成响应头输入。
- 根因：编译阶段的旧式选择器槽位构造，在同一族存在排除项时将 `RESPONSE_HEADERS_NAMES` 误判为未编译的标量族。尽管编译目标列表已选择保留的候选项，选择器仍被替换为空槽。修正后，两个响应头集合都归类为已编译族，并保留原始槽位。
- 原生 v3.0.17：`/usr/local` 的 `pkg-config --modversion modsecurity` 为 `3.0.17`。运行 `g++ -std=c++17 verification/gaps/probes/response_names_exclusion.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/response_names_exclusion && /tmp/response_names_exclusion`。测量矩阵：`fruit-key-first logged=1 expected=1`、`fruit-key-second logged=1 expected=1`、`value-only logged=0 expected=0`、`omitted-key logged=0 expected=0`、`empty-collection logged=0 expected=0`、`request-name-control logged=0 expected=0`；进程退出状态为 0。若加载/阶段出错或结果不符，探针会返回非零。两种输入顺序均包含两个保留名称。规则仅使用 pass/log；原生日志报告 `RESPONSE_HEADERS_NAMES:X-Fruit`，值为 `X-Fruit`。
- Rust：`cargo test -p modsec --test header_name_selectors --locked`；定向测试确认修复后，保留的头名称会触发记录 63807 的规则。修复前该测试因没有保留消息而失败。已有请求名称和响应名称控制均通过。
- 边界：原生探针及当前 Rust 回归不涉及外部流量或非合成数据。原生场景各自使用新事务；两个含保留键的场景反转了顺序。请求名称控制仅以不匹配的响应键检查未意外匹配，并非对 `REQUEST_HEADERS_NAMES` 路由的测量；现有 Rust 请求名称选择器回归提供请求族控制。这仅是普通数据投影的窄范围观察，不代表广泛兼容性。
