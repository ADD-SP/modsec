# 依赖与 PCRE2 审计

本组件使用 `pcre2` 0.2.11（`pcre2-sys` 0.2.10），由工作区锁文件固定。生产代码仅依赖高级封装 crate；本工作区没有直接 FFI 或 `unsafe` 块。`pcre2-sys` 提供原生边界：可通过 `pkg-config` 查找 PCRE2，并使用 `cc` 支持捆绑构建路径。因此构建需要兼容的 PCRE2 开发环境，或该 sys crate 所支持的原生构建工具。调用为同步方式，不需要异步运行时。

`pcre2::bytes::Regex` 编译可复用的字节模式。私有 matcher 接受字节切片，传播编译/搜索错误（包括引擎限制），并返回相对于原始 subject 的可选捕获字节范围；未匹配组为 `None`。调用方使用范围时必须保证 subject 仍有效。编译代码由封装对象持有，并在 Rust 生命周期结束时释放。封装编译表达式可用于共享规则集；每次匹配状态由依赖内部管理。不要直接添加原生句柄，也不要声称超出封装 API 文档的线程保证。匹配错误必须作为错误传播，不能当作未匹配处理。

封装使用其文档规定的默认选项：当前项目不提供逐模式 PCRE2 选项/配置 API，也不转换 ModSecurity 专用正则标志。编译和匹配均可能失败；无效模式、原生编译失败以及 PCRE2 匹配/深度/资源限制都可能返回错误。subject 使用字节 API，无需 UTF-8 转换；但当前 Rust API 接收的模式声明为 UTF-8 `str`。捕获范围是数值范围，调用方必须确保它们仅用于原 subject，且不得用于更短的 subject。本文不声称所有 ModSecurity PCRE2 设置或限制均与 v3.0.17 相同。

## 可选 CRS 编译自测

针对未修改的固定版本检出运行：`MODSEC_CRS_ROOT=/opt/owasp-crs-4.31.0 cargo test -p modsec --test crs_regex_compile --locked -- --nocapture`。测试使用生成的 SecRule 语法解析器识别 `@rx` 声明，仅编译静态模式。它将静态编译成功、失败与跳过的动态宏模式分别统计；不匹配 subject、不提供攻击样本，也不代表完整 CRS 加载/兼容性。仅扫描 `rules` 下 `.conf` 文件中支持的逻辑 SecRule 形式；其他语法形态（包括其他文件位置）未覆盖。固定 CRS 实测结果为静态成功 335、错误 0、动态跳过 0。此测试在常规测试套件中标记为 ignored；使用 `-- --ignored` 运行，若未设置 `MODSEC_CRS_ROOT` 会明确失败。

## 许可证义务

封装 crate 和 sys crate 声明 MIT 或 Apache-2.0 双许可证；锁定图中的传递依赖也声明宽松的 MIT/Apache-2.0 或 ISC 条款（应针对实际锁文件逐项核实 registry 元数据）。`OR` 表示使用者可选择其中任一许可证，并遵守该许可证的通知及条款。分发时保留上游声明并附带适用许可证文本。本清单不是法律意见。发布前应运行仓库批准的 `cargo-deny` 策略，审查所有解析到的包及来源。#64 正在协调根目录策略，因此本组件不引入冲突的根目录 cargo-deny 配置。

## 可复现的来源发布时间审计

策略要求从 crate 版本发布时间起严格超过 336 小时；不能使用更新时间、下载时间或本地缓存时间。对 `Cargo.lock` 中每个 registry 包/版本查询 crates.io 公共版本 API，例如：

```sh
curl -fsSL https://crates.io/api/v1/crates/pcre2/0.2.11 | jq -r '.version.created_at'
```

审计时间为 2026-12-14 UTC。对锁文件中的每个 registry 包/版本查询 crates.io 精确版本 API，发布时间均超过 336 小时，API checksum 与锁文件一致。英文版列出完整包、版本、时间和 checksum 清单。原有问题通过 `cc 1.2.40`、`find-msvc-tools 0.1.5` 和 `jobserver 0.1.32` 解决；旧 jobserver 依赖图不再包含 `getrandom`。`cargo test --workspace --locked` 通过（8 项）。锁文件变化后须重新审计。
