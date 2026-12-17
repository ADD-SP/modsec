# 请求体面向规则的阶段快照

ModSecurity v3.0.17 在阶段1向规则发布空的 `REQUEST_BODY` 与空的 `REQUEST_BODY_LENGTH`，即使宿主已附加普通 `text/plain` 字节也如此。这不改变事务借用的 `request_body()` 视图。请求体处理完成后，规则求值使用已检查请求体：默认策略下为完整字节，`ProcessPartial` 下为有界前缀。该规则可见的已检查视图会保留至后续阶段；阶段1的标量扩展仍是原始空快照。

在已测原生情形中，缺少请求体与存在零字节请求体都发布空值；直接变量选择仍存在，基数为一。不可将空字符串推断为数字零。随附原生报告记录阶段1至5、1024/4 限制下的阶段结果、长度及宿主 getter 差异。

在提供的参考镜像中解压 `verification/gaps/evidence/T971-native-request-body-phase-evidence.tar.gz` 并运行 `./reproduce.sh`，即可复现配对原生证据。Rust 永久回归：`cargo test --workspace --locked --test request_body_contracts request_body_phase_snapshot`。范围不包括 JSON/form 来源或响应变量改动。
