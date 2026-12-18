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
