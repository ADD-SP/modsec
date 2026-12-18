# T2779：显式请求体提交与阶段处理

完整原始输入、命令、版本、检查与范围见同目录英文证据记录。基线为
`41cff9b5cf085e21558c2c60fd06121aecac5431`；生产代码与回归实测版本为
`f12d79d217185ead7ab10242f5bb5e5fc92f596b`。原生参照为未经修改的 v3.0.17。

新增 `Transaction::submit_request_body` 只接收一个完整借用块，在阶段二前
分别返回 append 成功标志、保留长度和干预状态。不执行规则。超过 Reject
上限时丢弃整个块；ProcessPartial 保留前缀。宿主应处理干预；只有宿主明确
决定继续，才调用 `process_request_body`。不能据此假设所有拒绝都继续执行。
现有完整附件 API 的阶段二拒绝契约不变。

上限 8、输入 `bananaaaa`（9 字节）的实测：On/Reject 返回成功、保留 0、
403 干预；ProcessPartial 返回失败、保留 8、无干预；DetectionOnly/Reject
保留 0、无干预；Off/Reject 不运行规则；Access Off/Reject 仍有 403、
不运行阶段二规则。启用引擎与检查时，显式继续可触发空体谓词、TX 写入，
并关联阶段三、五消息。INBOUND_DATA_ERROR=1，REQBODY_ERROR=0。
直接 INBOUND_DATA_ERROR 规则先前没有解析值（宏已有值），本次统一接入
事务状态；独立阶段二拒绝规则仍产生 418。

运行 `bash verification/request-reject-phase/run.sh` 重现。本地夹具仅包含普通
水果字节；不修改官方输入。原始输出保留时序与事务标识，不归一化。
57 项请求体测试、321 项库测试（包括 §2.1）、nightly fmt 和 all-target
Clippy 均通过。干净容器最初缺少离线 registry 索引，转移锁定依赖源码 vendor
后完成无预热构建及最终更新构建；详细命令和日志见英文记录与 checks。
未更改依赖、锁文件或编译设置。

没有新增或修改 unsafe 对象。间接受影响对象为 detector::detect_sqli 与
 detector::detect_xss 的现有两个 C 调用块；已向 Driver 请求专职 Safety 与
第二独立审查。独立结论尚为 HELD，常规测试不代替安全专项。

仍为 HELD：Rust 多块 append 等价、其他干预轮询/重入顺序、非普通文本
处理器、完整官方/CRS、随机集成验收、覆盖率和旧附件 API 的原生等价。
原生多块观察并不表示本次实现了流式 API。T2772 负责投影，T2766 负责表单
错误初始化。本次仅交付明确范围，不关闭整个 Reject Gap。

## 当前主线集成（2026-12-18）

实际三方检查 `git merge-tree --write-tree 8025943def75f2304e621cf70a13e062a80048a5 3fc87795dfa61f4c24bdc4fa395b46a9a764e99b` 返回 1；原始输出见
`checks/integration/merge.txt`。合并提交
`4ccc806491e551a7b5ec453bc2737b9e6563c177` 集成该主线。两个冲突分别在
`lib.rs`（同时保留显式提交/inbound 状态以及主线的 URLENCODED 处理器错误标量条件赋值）
和测试模块清单（保留 `form_error_state` 与 `reject_submission`）；其余自动合并。
未修改官方输入或预期。

该合并版本的独立命令与结果：
- `cargo test -p modsec --test request_body_contracts --locked --offline`：58 通过，见 `checks/integration/contracts.log`。
- 无预热、无 sccache 的干净容器执行 `cargo build -p modsec --locked --offline`：通过，见 `checks/integration/clean-build.log`。缺失离线索引通过本地锁定源码 vendor 解决，没有升级依赖。旧检出应用 `git diff --binary 8025943def75f2304e621cf70a13e062a80048a5 4ccc806491e551a7b5ec453bc2737b9e6563c177 | git apply`；源码 vendor 包 SHA256 为 `d023ba5410380c38c8f81585874596181d74316b06684648e2403b4d92c51fd0`。
- 作业 `job-0000000000004841`：`cargo test --workspace --locked` 通过（原始工件 `39a39367-5764-45a2-ba9e-541e398304a8`）；`cargo run -p modsec --locked --example three_transactions` 通过，GET Continue / POST 403 / GET Continue（`fc0e3974-53ab-4612-8cf1-05353048c1f8`）；`cargo clippy -p modsec --all-targets --locked -- -D warnings` 通过（`69897029-275d-4cf8-8dc4-5754c0e4e7a6`）。
- `cargo +nightly fmt --all -- --check` 初次仅因测试模块顺序失败；纯格式提交 `f6101ab6e870b636fcc0e6a212cf56439290354d` 修复后同一检查通过（`checks/integration/fmt.log`）。其余结果复用：仅独立测试模块声明重排，生产代码和断言不变。

沿用 Cargo 配置；无新增依赖或直接 unsafe 对象，上述间接 §6.4 清单不变。
新 head 的独立审查及 Safety 仍为 HELD，等待独立报告。此前所有 HELD 范围保持
HELD；本更新仅为集成证据，不扩大兼容性声明。


## 原生组合及主线更新（2026-12-18）

本节替代前面的间接安全清单（尤其是历史“无项目 unsafe impl”表述）。
先在 5fd88a217 合并主线 805fc99e3aa21e535d4261e0041a30a066767040，
随后在 15aeb6d0db5e44d40f8d931bee84bfcab9d9eb8d 无冲突合并实际主线
078f0ec1494956c34b8e8c3a90bbc59bb585ef80；没有新增语义冲突处理。
主线增加 GEO 模式/计数和动态目标处理，集成路径需要新 head 实测。

永久普通数据夹具位于 crates/modsec/tests/request_body_contracts/native_composition.rs，
覆盖 Reject/ProcessPartial/恰好上限提交后显式执行阶段 2、本地 MMDB 数字地址命中/
未命中及两个检测器阴性对照、阶段 3 消息关联、事务移动、数据库所有权跨线程移动/
工作线程析构、并发共享查询、复制结果寿命及普通错误。这是功能/保护测试，
不是差分或漏洞探测。

在 277c83d5adba1225700a188f58b7f217524dafd3，作业 job-0000000000004885：
request_body_contracts 锁定离线测试 61 通过；库测试 329 通过（另有子进程用例）；
three_transactions 示例通过；受影响 crate all-target Clippy -D warnings
通过；nightly fmt 通过。精确命令见对应英文版及 checks/native-composition/。
sanitizers/run.sh 对 Geo/检测器 C 桥归档启用 GCC ASan+UBSan，
三个 native_composition 测试通过、无诊断，并保留归档/可执行文件符号及运行时链接证据。
Rust 本身与系统 libmaxminddb 未插桩；不声明 TSan/Miri 结果。
完整原始归档 4789de4b-fd11-40b9-b28d-f975ae4bf22c，
SHA256 9f50d5beb619cd21ba313c94b0327ef213a8f755af232f36ce1c6d3be90cff6f。
新合并版本仍需新检查；不把旧成功声明为新版本执行。

在 15aeb6d0db5e44d40f8d931bee84bfcab9d9eb8d 的干净锁定构建通过。
create_container(clean=true)，初始检出 277c83d5，无预热/共享 sccache；
应用该检出到目标版本的 git diff --binary，补丁 SHA256
5f96882d87f2fb55dfe43040c2af78720717efdf3000f35c939f2c809e9acfc3；
传入本地 cargo vendor --locked --offline 源码归档，SHA256
175a9e68c18b1e3213cec725c4b3bc0018bf3f7c78f793112993fc763ef262ab；
仅配置源码替换后执行 cargo build -p modsec --locked --offline。
精确配置/命令同英文版；原始日志 checks/native-composition/clean-build.log，
工件 7c89b7e7-fb27-448f-8164-276ab67bb38c。保留继承 Cargo flags。
本切片没有依赖增加/升级或锁文件变化（§6.2）。

当前切片完整 §6.4 清单：
- 直接：没有新增/修改 unsafe 函数、块、impl。
- 间接含 unsafe 的安全封装：modsec::detector::{detect_sqli,detect_xss}；
  modsec::geo::GeoDatabase::{open,lookup}（原生调用和字段切片复制）；
  <GeoDatabase as Drop>::drop。
- 间接 unsafe impl：Send for GeoDatabase、Sync for GeoDatabase，无泛型。
  新提交路径可进入既有操作符路径，规则/数据库可共享，事务可跨线程移动。
- ABI/原生依赖：detector_abi.c::{modsec_detect_sqli,modsec_detect_xss}
  与固定 libinjection；geo_abi.c::{modsec_geo_open,modsec_geo_lookup,modsec_geo_close}
  与系统 libmaxminddb 1.12.2。契约/布局/所有权未修改。
  其他依赖操作通过安全 Rust 接口，不增加项目自写 unsafe 对象。

新 head 的独立 Safety 及两名审查结论仍为 HELD；作者功能/消毒器运行不替代
独立安全结论。此前排除范围以及整体 §5.5 gap 仍为 HELD/PARTIAL。

## 主线协调（2026-12-18，7c9afeb7）

已在 `d1e509940c493fa7c5785a8cee53634b7de4def8` 合入实际主线
`7c9afeb7a35839980eb7bf6f834360c0078a5de4`。唯一文本冲突是共享请求体
测试入口，保留 host_attachment、reject_submission、native_composition
三个模块。生产 compile/evaluate 状态传递无文本冲突；保留主线追加参数、
multiMatch、ctl 与宿主附加行为。

集成检查发现提交接口未阻止 Off 模式下 evaluate_logging 后附加请求体。
新增公开 API 回归实测接受该调用（checks/main-reconciliation 中保留失败
日志），但接口文档承诺 TooLate 类型错误。现在与主线宿主附加接口一样
检查阶段调用计数，并保留原有保护。回归覆盖 On/DetectionOnly/Off 及请求体、
响应头/体、日志和日志求值调用，错误后请求体仍缺失。这是生命周期验证，
不表示新增官方兼容性结论。无依赖、锁文件或 unsafe 契约变动，上述完整清单
仍适用。新集成检查、独立审查和 Safety 在记录实测结果前均为 HELD；原排除
范围继续 HELD，总体差距仍为 PARTIAL。

## 当前主线协调与实测检查（2026-12-18）

在 029c3611e4a1d9a39caa06d34996facbaf6ef8b6 合入实际主线
f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284。两处文本冲突分别保留
state.rs 的 inbound_data_error/urlencoded_error 方法与 variables.rs 的两个
选择器分支；没有重写投影或表单生产器。随后在
da68e799e359c2d2bd22767735952fa73283be0d 无冲突合入实际主线
18cdda9eef2608c349c956f50ba6fffc28e1704b，保留其审计序列化实现。
没有依赖、锁文件或 unsafe 对象变更；前述完整间接影响清单仍适用。

job4928 在 029c3611 分别通过 body70、lib331、messages295、示例、
Clippy 和 fmt。额外调用已移除的 phase_diagnostics 测试二进制在执行前失败；
相关模块已合并在 message_logging 并实际通过。此为命令选择错误，不是引擎
失败。原始错误保留在 checks/current-main/removed-target-error.log。
job4930 在 da68e799 首先纠正为 message_logging ctl_rule_engine，6 项通过
（过滤289项），随后 body70、messages295、audit78、lib331及子进程测试、
§2.1示例、受影响包 all-target Clippy -D warnings、nightly fmt 均分别通过。
英文版列出完整逐项命令；原始日志位于 checks/current-main/。
归档 e75b2e9c-31fb-4fec-928e-1c8e80b44655，SHA256
a0b096ee9d6ea840bfa01135dca0a1ea3a854311e27733854f81307edb1c462b。
旧 workspace 结果仅适用于其记录版本，本次没有声称重新执行 workspace，
已重跑变更及受影响套件。

干净构建使用 create_container(clean=true)，初始检出029c3611，无预热或共享
sccache；应用到da68e799的二进制源代码差异（SHA256
499667903697c256cbe304e8b3883f6afbcbb0d0cdc8d0c3ddb08e58d4f3d624）。
传输 cargo vendor --locked --offline 生成的纯源码归档（SHA256
aba17b3ef06506476ccb3beefeee7e061b4088caf7fb9941453ffe3cb07b8599）。
以英文版所列 local-vendor 配置执行 build -p modsec --locked --offline，
通过，见 clean-build.log。保留继承的Cargo设置，未删除target或全局覆盖lint。

官方复跑：job4928 使用run.sh的g++命令构建native.cpp，在未经修改的
ModSecurity v3.0.17上运行相同五个控制及普通夹具，均退出0。native-*.log
保留每次调用、保留字节、干预及关联阶段消息；源代码、配置、原始输入及
规范化限制同前。这些是作者实测，不代替独立复验，不声称新增流式兼容性。

专职Safety最新c0c53afe报告（review6406522183）仍将Geo证据标记为不足。
此门槛未解决，作者测试不能替代。两位独立审查及Safety须核对当前发布head，
合并仍HELD。§5.5总体PARTIAL，所有原排除范围继续HELD。
