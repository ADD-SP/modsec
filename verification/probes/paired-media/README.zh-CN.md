# T-1319 响应媒体类型/阶段时序成对证据

仅使用本地合成输入；无网络流量、安全载荷、畸形输入或请求侧测试。原生源码是设计者的客户端，Rust 源码为 `crates/modsec/examples/response_media_timing.rs`。两个客户端使用完全相同的物理 `shared.conf` 和 `inputs.tsv`。配置含 Access On、允许 `text/plain`、5 字节 Reject 及阶段标记，特意不清除 MIME 类型。输入顺序为：上限内且媒体匹配、匹配媒体超限一字节、另一普通媒体超限一字节。测量了配置列表和空列表两种变体。`shared.conf` 含 `SecResponseBodyMimeType text/plain`；`shared-empty-mime.conf` 仅删除此指令（配置列表为空）。每个客户端分别加载每个物理配置一次，并运行相同的三个独立事务。

## 复现

在仓库根目录使用 stable Rust 1.100.1：

```sh
RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example response_media_timing
./target/debug/examples/response_media_timing verification/probes/paired-media/shared.conf >verification/probes/paired-media/rust.stdout 2>verification/probes/paired-media/rust.stderr
```

Rust 客户端读取共享配置并按文件顺序运行三个固定输入。原生源码由参与设计者针对已安装的公开 ModSecurity v3.0.17 编译和运行；使用已归档的原生 stdout/stderr 与构建日志，不使用预编译二进制。保留设计者原始复现脚本作为命令背景文本；Rust 复现不依赖该脚本。

## 结果与边界

`native.stdout`/`native-empty-mime.stdout` 是参考观测，`rust.stdout`/`rust-empty-mime.stdout` 是作者自测。原生 append API 在附加阶段处理大小拒绝并报告 API 保留体为空，调用方源数据仍未改变。Rust attach API 是不同的纯附加操作；显式执行第 4 阶段时返回 `ResponseBodyRejected`，但 `Transaction::response_body()` 仍暴露借用的原始字节。两端均在第 4 阶段语义拒绝匹配媒体的超限响应，拒绝后均不产生依赖响应体的 P4/P5 规则标记；原生报告附加阶段的破坏性 403 干预，Rust 报告第 4 阶段状态 403。原生附加拒绝后仍执行无条件 P4 标记；Rust 第 4 阶段在任何 P4 标记规则运行前返回拒绝。对于未配置媒体的超限响应，原生 append 无干预且不保留响应体；Rust attach 成功，第 4 阶段仍返回拒绝。这是测得的不同生命周期/API 结果，不是修改 Rust 契约的证据。既有 `crates/modsec/tests/response_body_limit.rs`（独立于 MIME 过滤器拒绝）断言保持不变。既有 MIME 文档也未改动；不可推断响应体上限由 MIME 类型控制。

空列表配置下，原生 append 对两种超限媒体均产生 403 干预并保留空 API 响应体；上限内响应正常执行 body 阶段。Rust 附加仍成功且借用字节保持可见；第 4 阶段仍对任意媒体超限体拒绝。因此空列表与配置列表会改变原生 application/json 的附加干预（配置列表时无干预，空列表时 403），但不改变 Rust 阶段 4 的拒绝或附加结果。这并不能证明 append 和 phase API 等价。无请求侧覆盖。原生结果由设计者生成，未经独立确认；Rust 结果为作者自测。两种配置的具体输出和环境信息均在旁。`/opt/modsecurity-v3.0.17.tar.gz` SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。原生 append 生命周期与 Rust 公开 attach/phase 生命周期并非同一调用。

## T-1342 匹配的提交矩阵

修正后的阈值内/等于/超限、选中/未选中矩阵、原生延迟轮询控制、Rust 旧附加接口基线、新增 Rust 提交接口输出及最小证据，均记录于[`../../gaps/T-1319-response-append-timing.zh-CN.md`](../../gaps/T-1319-response-append-timing.zh-CN.md)和 `T-1342-native/REPORT.md`。修正后的 Reject/ProcessPartial 物理配置及六项输入夹具为 `Reject.conf`、`ProcessPartial.conf`、`T-1342-inputs.tsv`；SHA 与复现命令见 Gap 记录。不要将早期 `shared.conf` 或 `initial-clear` 控制用作本配对的替代。原生可执行文件不纳入仓库；`T-1342-native/reproduce.sh` 可基于本地 v3.0.17 安装重新构建。文本文件校验清单不含该二进制；`SHA256SUMS.archive` 保留原始完整归档清单。`check-observations.py` 对 41 项合成观察检查通过。原生材料来自参与测量的成员，Rust 结果为作者自测，均非独立验证。

## T-1398 第 5 阶段 message/logdata 展开

`T-1398-native/` 保存参与设计者使用未修改 v3.0.17 公开 C++17 API 的测量、准确配置与输入、直接选择器控制、原始输出、环境及原生报告。Rust `submit_response_body` 和旧 `attach_response_body` 对相同 `minimal.conf` 与 `inputs.tsv` 的运行输出及 `rust-SHA256SUMS` 亦保存在旁。详见仓库根目录双语文档 `response-body-logging-macros.md`，其中记录配对命令、发现、限制、原始 Gap 来源和聚焦修复。原生观察显示空保留体在 P5 message/logdata 中展开为空；ProcessPartial 仅展开保留前缀。Rust 独立的 P5 直接目标可见性限制已记录，本宏修复不改变该行为。
