# 当前主线冲突协调

代码版本：`8e654015c713e01815473b83d0d7113058ea2110`。父版本为原 PR
`6fd40189a670c7b9719a1467b22cdea27be18e5e` 与公开主线 `72a6711b5`。
对应 #1406 公开阻塞评论 7838407624。两侧原始证据均保留。
六个适配器冲突已协调：配置审计文件实际捕获与普通服务器文本保持独立；
保留源码名称/行号、上下文来源、实际文件断言、两种筛选模式和双语指南。
自动合并的引擎保留实际匹配解释和主线观测变更。已与 Design 的 T-2907、
T-2910 协调具体接口约束，未交换隔离审查结论。

## 命令与结果

完整命令、版本、源文件/输入哈希、原始输入/预期、双方原始帧、断言和完整清单
位于 `checks.tar.gz`；仅排除生成的可执行文件。档案标识和 SHA256 见英文同版。
全部 Rust 检查继承 Cargo 设置，设置 CARGO_NET_OFFLINE=true：

- `cargo build -p modsec-reference-regression-replay --locked` 通过。
- `cargo test -p modsec --test message_logging --locked`：304 通过。
- `cargo test -p modsec-reference-regression-replay --locked`：11 通过。
- `python3 -m unittest discover -s verification/modsecurity-regression`：69 通过，含实际已知答案、负向和故障控制。
- `cargo test --workspace --locked`：通过，含 §2.1 与文档测试。
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：通过。
- `cargo +nightly fmt --all -- --check`：通过。

逐字对照命令保存在 `ordinary-{server,audit}.command`，使用本地原版 v3.0.17
公开接口与不改动的已筛选普通夹具。两个命令均退出 **1**，不是全绿：服务器模式
原版 6 通过，Rust 5 通过、1 个已有调试断言失败；审计模式原版 8 通过，Rust
2 通过、6 个已有失败（与 T2888 的限定结果相同）。这是原始断言结果，不是完整
行为兼容性。部分观测比较仍为 held，未执行的原始项不计通过。
`summary.json` 提供计数，完整逐例与未执行清单在档案中。

## 干净锁定构建与限制

`clean-build.log` 记录相同代码在 clean=true 容器中执行上述 locked/offline 构建
成功；没有预热或共享 sccache。rustc/cargo 1.100.1、Linux GNU。干净镜像曾缺少
json-event-parser，因此离线复制已有本地 Cargo registry 缓存和索引；没有下载或
重新解析依赖。供应档案 SHA256：
`8f32abc2aaac032f97a3e783460163da36b77b651c5abec630da8cee7ae3852c`。
复现时向干净容器的 Cargo home 复制已有缓存/索引，保留继承标志，再执行上述
命令。日志显示包括 json-event-parser 0.3.0 在内的依赖实际重新编译。

无新增依赖、锁文件或 unsafe 变更。发布新 head 后仍须独立增量审查解析冲突的
replay 路径和自动合并的引擎代码，旧 head 结论不能替代。原有限制全部保留，Gap
不关闭，§2.2 未达成。本次证据文档提交不改变已测源码，复用上述准确代码 SHA 的检查。
