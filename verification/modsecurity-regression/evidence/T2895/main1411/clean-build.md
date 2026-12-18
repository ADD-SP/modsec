# Clean locked affected build

Exact code d0a3083f6e69966d81df64a9092b1f577f2d2483. clean=true container,
no preheated artifacts or shared sccache. Initial offline build could not find
json-event-parser (clean-initial.log). Supplied only the existing local Cargo
registry cache/index, archive SHA256
fb8e3f9d34d7ee36dae0f5f0666d0791c9fb83eb52782ede96d009a1723df508.
No network or dependency changes. First timing wrapper used a missing external
`time`; corrected to Bash timing without changing the build. Complete fault
and corrected execution are retained in clean-build.log.

`CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked`
PASS in 26.49s. Clean image inherited linker flags lacked -D warnings; additionally
ran cargo rustc for modsec library and replay binary with local `-- -D warnings`,
both PASS, without replacing inherited Cargo settings. Versions, lock hash,
commands and separate exit statuses are in the log. Artifact
1be4b265-354e-455d-9677-9c07a4aaa020, SHA256
faa49268df275eb3306709387b22c3b5ced4026f2eb0487e64a3f3dc815455af.

# 干净锁定受影响构建

精确代码 d0a3083f6e69966d81df64a9092b1f577f2d2483。clean=true 容器无预热
制品和共享 sccache。初次离线构建缺少 json-event-parser，见 clean-initial.log。
仅离线供应已有本地 Cargo 注册表缓存/索引，归档 SHA256 如上，无网络或依赖变更。
首次计时包装调用了不存在的外部 time，改用 Bash 计时后重跑；完整故障及修正记录
保留在 clean-build.log。

上述锁定离线构建通过（26.49秒）。干净镜像继承的链接参数未含 -D warnings，
额外对 modsec 库和 replay 二进制分别执行 cargo rustc，局部添加 -- -D warnings，
均通过且未替换继承设置。日志分别记录版本、锁哈希、命令及退出状态。制品及哈希如上。
