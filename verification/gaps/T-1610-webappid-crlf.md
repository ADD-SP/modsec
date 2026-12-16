# T-1610: bare `SecWebAppId` CRLF effective value

## Scope and evidence

A native v3.0.17 public-API characterization on the exact ordinary single-space `SecWebAppId Plum` line found that an LF physical line reads back `Plum`, while CRLF reads back the four ASCII bytes `Plum` followed by CR (`Plum\r`). The native rule pass/log sequence for exact `WEBAPPID @streq Plum` is 82930 then 82931 on LF and only 82930 on CRLF. File, memory and labeled Include loads were exercised freshly. The raw outputs, byte-exact fixtures and executable sources are retained in `verification/T1610/` (source archive referenced by its README). No other/native cases are claimed.

The Rust regressions in `crates/modsec/tests/web_app_id.rs` assert exact getter bytes and observable rule outcomes for direct LF/CRLF sources and a CRLF Include child. The direct test uses the public in-memory API; the Include test uses the public file API. The Include-child outcome now matches the archived native readback and event sequence: `Plum\r`, with only event 82930. Production lowering recovers CR only for a bare ASCII operand whose exact original separator is one ASCII space, using the existing logical-to-physical extent and physical-source backing. Shared logical-line framing is unchanged; typed diagnostics are untouched.

## Reproduction / reproduction

- Rust: `cargo test -p modsec --test web_app_id --locked`
- Native evidence/source: follow `verification/T1610/README.md`, `environment.txt`, `run.sh`, `native.cpp`, `raw/status.txt`, and `REPORT.md`. The original native run is retained; this change did not repeat native execution.
- Rust version/lockfile: use `rust-toolchain.toml` and committed `Cargo.lock` in the repository checkout.

## 中文

原生 v3.0.17 公共 API 对照仅覆盖普通单空格的 `SecWebAppId Plum`：LF 行读回 `Plum`，CRLF 行读回 `Plum\r`。精确匹配规则的原生顺序事件分别为 82930、82931，以及仅 82930。文件、内存和带标签 Include 均使用独立加载。原始输出、逐字节夹具及可执行来源保存在 `verification/T1610/`，来源归档见 README；不对其他原生输入作结论。

Rust 回归测试通过公开 API 检查直接 LF/CRLF 源及 CRLF Include 子文件的精确 getter 字节和规则结果。Include 子文件结果与保存的原生结果一致：`Plum\r`，且仅有事件 82930。仅在普通 ASCII 裸值、恰好一个 ASCII 分隔空格时，lowering 依据现有物理范围与原始源码恢复 CR；不改变共享逻辑行处理，也不改变强类型诊断。
