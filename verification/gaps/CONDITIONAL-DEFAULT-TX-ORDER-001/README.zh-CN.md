# CONDITIONAL-DEFAULT-TX-ORDER-001

类别：语义差异。状态：**开放；作者已修复，等待独立复验与关闭**。任务 T-2915，原发现任务 T-2905，发现版本 `2c9d05ee4215b1c9bcaa5d5fa764843924c5e774`。原始 artifact 为 `2845de30-a67f-45f2-b50e-1b653b2b096b`，SHA-256 `cf21017376e89aa6823bf1ca56300c713b2bed5680b741fe0007ea8e0ac8516b`，缩减 job `job-0000000000005035` 成功。原完整/最小输入保存在 `original-full.conf`、`original-reduced.conf`。

作者在公共主线 `e004aee19701ef9de863d23c588474fc4e8ffa43` 独立重现。`minimal.conf` 为三行配置：启用引擎；第一阶段默认 pass 并设 TX.fruit=pear；匹配 POST 的条件规则 deny/425 并设 TX.fruit=apple。两端均接受并干预 425，但原生最终值 pear、修复前 Rust 为 apple，修复后为 pear。新鲜 GET 均无干预且无值。`before.txt` 保存九组配置各 POST/GET/POST，`after.txt` 另含原始输入及错误路径。原生阶段返回 1 仅表示执行成功，不能推断无干预。

根因：编译器把条件规则的默认赋值追加到 Deny/Redirect 后，求值提前返回，赋值未执行。SecAction 已在 #1403 采用在干预前插入默认赋值，因此其对照一致。现在将同一插入策略推广到所有编译规则，保留显式赋值、默认赋值、有效干预的顺序，不识别输入、ID 或测试文件。未修改求值器、状态、unsafe 或依赖。

三个永久分组测试覆盖 deny/drop/redirect/allow/pass、前后声明的默认值、宏和数值顺序、删除、DetectionOnly、阶段隔离、未匹配及新鲜事务，并保留现有不支持/非法默认值的拒绝检查。修复前三项均因跳过默认赋值失败，修复后均通过。原完整输入的原生和修复后 Rust 均得到 fruit=nectarine、count=8、状态 425。配对客户端仅执行请求头阶段；原 artifact 还保留后续阶段消息。不宣称任意链、目标更新、自定义扩展、完整审计日志或全部兼容。

复现命令逐条见内容对应的英文 README：用 g++ 和 pkg-config 编译本目录 native.cpp，将 rust.rs 临时复制为 Cargo example，用继承配置、锁定离线依赖构建，遍历本目录配置分别执行两端，再删除临时 example；用 `cargo test --locked -p modsec --test default_action_groups conditional_` 运行永久回归。错误配置故意返回非零，循环不可启用遇错立即退出。没有通用自动判定器，保留原始输出直接核对；SecAction、pass、未匹配是已知正负对照，客户端也分别处理缺少参数/文件。版本与摘要保存在 environment.txt：Linux x86_64、Rust/Cargo 1.100.1、g++ 14.2.0、未修改的本地 ModSecurity 3.0.17，官方源码包摘要符合附录 A。无网络流量或插桩。§6.2 无新增依赖版本。

仍存在两项独立差异：update.conf 中原生 setvar-only 动作更新在默认值之后执行并抑制声明的 deny，而修复后 Rust 仍 deny 并跳过更新，登记在 TX-ACTION-UPDATE-001；invalid.conf 名称虽为 invalid，原生实际接受无等号 setvar 并赋值 1，Rust 拒绝，另登记 DEFAULT-TX-IMPLICIT-ONE-001。没有隐瞒或声称这些已修复，也没有削弱既有断言。

作者判断 §6.4 无直接修改的 unsafe 对象：仅安全 Vec 插入，不修改 FFI、契约、生命周期、Send/Sync 或依赖。请求独立核对间接影响；普通测试不替代该结论。此记录不关闭任何 Gap，§2.2 尚未达成。
