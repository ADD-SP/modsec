# T-2639 author checks / 作者检查

Checked implementation revision: `3352679e9481299b84d6b574d564ed8911b44b6f`.
Job: `job-0000000000004696`, clean dedicated checkout, locked dependencies,
inherited Cargo flags, default features. Each command ran separately and exited 0.
No broad test execution; each selected ordinary test ran exactly once.

| Scope | Command | Outcome |
| --- | --- | --- |
| Affected build | `cargo build -p modsec --locked` | Passed |
| Normal/boundary paired regression | `cargo test -p modsec --locked --test request_fields response_garden::response_metadata_matches_native_direct_count_and_readback -- --exact` | 1 passed; 120 paired transactions |
| Structured errors | `cargo test -p modsec --locked --test request_fields response_garden::invalid_response_header_patterns_return_structured_errors -- --exact` | 1 passed |
| Existing §2.1 | `cargo test -p modsec --locked --test phase1 section_2_1_get_post_get_ruleset_is_transaction_local -- --exact` | 1 passed |
| Formatting | `cargo +nightly fmt --all -- --check` | Passed |
| All-target lint, affected crate | `cargo clippy -p modsec --locked --all-targets -- -D warnings` | Passed |
| Native public client | `c++ -std=c++17 -Wall -Wextra -Werror verification/response-garden/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/response-checks/native` | Passed |
| Runtime version and direct minimized record | `/tmp/response-checks/native verification/response-garden/minimized/direct.conf verification/response-garden/minimized/inputs.tsv > /tmp/response-checks/native-runtime.txt` then `cmp /tmp/response-checks/native-runtime.txt verification/response-garden/minimized/direct.native` | Passed |

Raw commands, per-command logs, revision and outcomes: artifact
`5bffe550-262d-4239-a527-4225d0292b3a` (`T-2639-exact-head-checks.tar.gz`,
SHA-256 `c82f1cd5f2fc7395633fe107ba060626a427af2c2253a2b887920d19c065a733`).
Status-only artifact: `63903574-b379-4fd4-b680-a5a505fa2477`.
This file is a documentation-only follow-up; no executable changes after checks.

## 中文

被测实现版本、命令和逐项结果见上表。独立干净检出使用锁定依赖、继承 Cargo
配置和默认功能；八项命令分别成功。两个专项普通测试和 §2.1 各实际运行一项；
正常/边界测试核对 120 个配对事务。未执行宽泛测试。构建、测试、格式、Clippy
与原版公开客户端检查分别记录；原始日志、命令、版本和结果保存于上述制品。
本文件仅补充文档，不改变已测可执行代码。这是作者证据，不替代独立审查或
独立兼容性确认；范围与限制见 README.zh-CN.md，Gap 保持开放。
