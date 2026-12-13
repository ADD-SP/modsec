# CRS Regression Fixture Adapter

## English

This standalone, offline utility inventories YAML/YML files under the OWASP CRS v4.31.0 regression fixture directory in deterministic path order. Its current output is JSON Lines metadata containing each relative path and the exact source bytes (lowercase hex), plus an explicit `unassessable` status. It does not claim to decode requests or expectations and emits no fabricated case-v1 records. This preserves all fixture content while clearly identifying the missing semantic adapter. It performs no network access and never contacts a target.

Run with `cargo run --manifest-path verification/crs/Cargo.toml -- [fixture-directory]`; output is written to stdout. Errors go to stderr and produce a nonzero exit.

## 中文

此独立离线工具按确定的路径顺序盘点 OWASP CRS v4.31.0 回归夹具目录中的 YAML/YML 文件。当前输出为 JSON Lines 元数据，包含相对路径、原始源文件字节（小写十六进制）及明确的 `unassessable` 状态。它不会声称已解码请求或预期结果，也不会伪造 case-v1 记录。该方式保留所有夹具内容，并明确标示尚缺少语义适配器。工具不访问网络，也不会连接任何目标。

运行命令：`cargo run --manifest-path verification/crs/Cargo.toml -- [fixture-directory]`；结果写入 stdout。错误写入 stderr，且以非零状态退出。
