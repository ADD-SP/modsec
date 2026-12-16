# T-1727 实现侧提前响应媒体标签对照证据

## 身份与版本

本报告属于参与设计者/实现侧证据，不是独立复验，也不是产品 PR；未修改仓库跟踪文件。临时 Rust 示例只写入 scratch 的 git archive 源码树。

* 修复主线、真正修改前版本 BEFORE：`dfacc32e2b0af527cafeffe9034b1b0fb4b475dc`（#883 合并）。
* 修改后 AFTER：`74d1198e0efc60f70de90d7d597a4d59f6e03486`。
* AFTER 的唯一直接父提交与 merge-base 均为 BEFORE；未将移动默认分支当成被测版本。endpoints.stdout 记录了归档源码、配置及锁文件与 Git 对象的逐字节核对；after-delta.patch 保存产品源码差量。两端 Cargo.lock 完全相同，没有依赖变更。
* native 使用我原先对未经修改的公开 v3.0.17 的实际结果，来自 artifact `8a5663c7-b9e2-4dba-8294-ab2e0c0e2f24`，原归档 SHA256 为 `f00a67644887036ea3a8faba5c958cdfcc9cffdf9ae11dd0871f0f9691adf971`。原源码及原始输出保留在 t1727-native/，原可执行二进制已从本源码包排除，未执行归档二进制。原 native 报告描述的是原始归档内容。

## 相同物理夹具与调用顺序

两次 Rust 运行均直接读取同一个 `/tmp/paired/t1727-native/shared.conf` 和 inputs.tsv，字节保持为 native 原件。SHA256：

* shared.conf：`0ac23d7a7a4a846c8bea10e2626280e47e2419cf859b5eb76ec61992723e15fe`
* inputs.tsv：`37d6fd04e1f32f6b35e91d2d084558c9ee46d4060f40f9ade1d94e5d4993ce43`

每个进程加载一次全部规则：SecRuleEngine On，40 条普通无害 pass/log 规则；包含 RESPONSE_CONTENT_TYPE 精确匹配、scalar/copy logdata、阶段 TX 副本、pear 见证与 mango 未命中。没有安全测试、策略、干预、攻击、插桩、网络、实时流量或响应体访问。49 行按原顺序执行，每行全新事务，只共享不可变规则集。包含 saffron/indigo、pear/plum、空值、缺失、无关头、空头切片、参数、键/值大小写、空格、前导分号、重复头最后值/空值、fresh absent/pear 和无附件控制。

native：processConnection(127.0.0.1,1234,127.0.0.1,80)，processURI("/palette","GET","1.1")，可选阶段1前附件，阶段1，可选1/2间附件，阶段2（未追加请求体），可选2后附件，阶段3(200,"HTTP/1.1")，阶段5。没有阶段4。

Rust：Request::with_uri(GET,/palette)，显式设置请求协议 HTTP/1.1、完整请求行 GET /palette HTTP/1.1、相同地址和端口，没有请求头/体。native 的 processURI 会给版本加 HTTP/ 前缀；Rust 使用的是得到的完整协议。创建事务并快照；按同样时点调用 attach_response_headers；顺序执行阶段1/2/3/5；只在阶段3前附加状态200及协议HTTP/1.1。保存全部 Result、按序消息及快照。这里实测动态附件（包括阶段1前），未另外测 Request builder 的预加载变体。

快照通过公开 messages() 读取按序 ID/msg/logdata，同时读取无损字节接口、tx_get 的 p1/p2/p3/p5、readback 标量、原始有序响应头和计数。缺失与存在空值分开；这些 ASCII 消息的显示文本与字节接口完全相同。所有真实阶段均执行，没有用投影代替阶段返回。临时程序只调用公开安全 Rust API。

## 实测结果

两端构建及49事务运行均退出0。native 加载40条规则，所有记录的调用返回1。两端 Rust 全部规则加载成功，各196个阶段返回均为 Ok(Continue)，所有附件返回 Ok(())。

| 与原 native 对照 | BEFORE | AFTER |
|---|---:|---:|
| 消息或 TX 有差异的事务 | 20/49 | 0/49 |
| 消息/TX快照字段差异 | 140 | 0 |
| 已保留消息前缀变化 | 0 | 0 |
| native null / Rust 存在空值宿主区别（不声称等价） | 60 | 60 |

BEFORE 的20个反例是 before1 和 between1_2 各10个非空标签事务（含fresh pear）。BEFORE 提前附件后的请求阶段文本仍为空，匹配 ID 与 TX 见证随之不同；后续 TX 副本日志及保留消息保持当时的错误值。AFTER 在所有已记录阶段的有序 ID、完整消息/logdata、TX 存在性和字节上均与 native 相同，不仅是最终标量相同。

before1 pear：native/AFTER 阶段1/2/3/5 均 scalar=[text/pear]；BEFORE 的1/2为 scalar=[]，3/5为 pear。between1_2 pear：native/AFTER 阶段1空、2/3/5 pear，TX.p1 下游始终为空。after2 pear：三者1/2空、3/5 pear。已保留记录不会被后来附件追改。

所有 after2、fresh-absent 和无附件控制即使 BEFORE 也相同。阶段3/5自身标量、匹配及本阶段TX见证在两端版本均一致；BEFORE 的后续 copy 日志仅在读取前面错误 TX 时不同。不能将累计快照差异误称为后期标量回归。逐例结果在 summary.tsv、原始 stdout、normalized.json 与 comparison.json。

参数在首个分号截止，不裁空白；值大小写与空格保留；头名大小写不敏感；重复头最后值优先，包含最后值为空；mango 从不匹配；49个全新事务和有序借用头计数均检查。没有响应体结论。

## 宿主模型限制与未覆盖范围

native 公开锚定变量 resolveFirst 在空标量时返回null；Rust readback 在附件前为None，在附加空切片或没有Content-Type的头后返回存在的单个空值。60个宿主差异全部是 native null/空字节 与 Rust present-empty/空字节；非空标量字节在 BEFORE 也都相同。两种宿主接口不结构等价，不能仅靠宿主读取推断规则阶段可见性。native 没有原子“空头切片附件”，零次add调用就是无操作；Rust保留空附件与未附件的区别。状态/协议经不同宿主API提供，但阶段边界相同。没有削弱宿主等价断言，而是单列确实不等价的观察。

未执行 builder预加载、阶段4/响应体、扩展上下文、动态操作符、规则计数语法、检测器/集合投影、后期修改/重复附件错误、强类型错误路径、任意字节、官方/CRS/随机语料。此临时49例不能替代作者永久正常/边界/错误/fresh回归或独立审查复验。历史 native 不支持的空 @streq 输入另行保留，不计入也未静默接受；本次共享文件沿用原生已接受的 @rx ^$ 空值判断。证据工作没有生产变更、新unsafe/FFI对象，不作§6.4安全结论。

## 复现与分项检查

准确命令见英文报告及 reproduce.sh。初始源码由 git archive <固定SHA> 导出，仅复制临时 client.rs 为 crates/modsec/examples/t1727_paired.rs。两端各使用独立 CARGO_TARGET_DIR=/tmp/paired/target-<side> 和 RUSTFLAGS=-D warnings：

* 构建：cargo build -p modsec --example t1727_paired --locked --offline，均退出0。
* 执行/比较：实际49例进程、compare.py 全部断言、selftest.py 两个已知水果消息/TX篡改拒绝控制、verify_endpoints.py 均退出0。
* Clippy：cargo clippy -p modsec --example t1727_paired --locked --offline --no-deps -- -D warnings，均退出0。
* 格式：rustfmt +nightly --edition 2024 --check client.rs，退出0。最终格式化源码已经重新构建和执行。

以上分别记录，不声称运行 workspace cargo test、产品全量格式、覆盖率或独立验收。原始 stdout/stderr 均保留，没有收集完整环境。

环境：rustc 1.100.1 (20ddd0171 2026-11-25)，cargo 1.100.1 (3acc79c0c 2026-11-05)，nightly rustfmt版本见provenance.txt，Linux x86_64，默认dev构建配置，无额外feature。native组件、源码、构建设置、许可证、公告来源核对及原命令在原provenance和报告中。无新增Rust依赖，仅复用相同锁定版本，不作为新发布依赖变更重新审核。

解包后，在拥有两个Git对象和镜像依赖的环境执行 bash reproduce.sh /workspace；脚本重新导出scratch、编译新二进制并保留结果，不执行归档二进制、不编辑仓库。若重新测native，先审阅原run.sh并重新编译native.cpp。verify_endpoints.py保存原测量的逐字节核对，使用本次原路径 /tmp/paired/before 与after。包中没有编译产物、target、.git、秘密或完整环境；包含所有临时可执行源码、物理输入、原始输出、比较器及锁文件。

复现脚本已经在新的scratch源码归档及两个独立新target中实际成功执行；原始stdout/stderr及reproduction/内的分项构建/Clippy日志保留。两次Rust输出与首次执行逐字节相同。随后也对复现树重新运行端点字节核对，退出0；最终脚本内额外直接调用这项已单独实测成功的核对。本次按指派复用历史native，不重新执行native；保证的是历史夹具字节相同，不声称可跨一次性工作区保存inode身份。当前两端Rust确实读取同一组解包后的物理文件。
