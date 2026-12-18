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
