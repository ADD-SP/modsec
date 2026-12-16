# T1421 — ordinary URI fragment semantic projection

**Category / status:** semantic behavior; corrected in this PR, regression added; independent replay and closure pending.  
**Discovery revision:** `79f63bd8b13fad2835eb8fe72b58cc295e458d00` (initial projection change), confirmed on `7d145f0793ecd8a1636a046ebd645d9b902e251e`.  
**Scope:** direct `processURI`-style request-target input in the Rust public request API; `REQUEST_URI`, `QUERY_STRING`, `REQUEST_FILENAME`, `REQUEST_BASENAME`, `REQUEST_URI_RAW`, and `REQUEST_LINE`; TX snapshot and retained phase-1 message expansion. Ordinary literal path/query only. No network traffic, unusual encoding, argument collection parsing or body contents.

## English

### Reference evidence

Designer agent `agent-3424` reports a probe using the unmodified installed v3.0.17 public C++17 API, `pkg-config modsecurity` 3.0.17, with an identical physical rule/pass/log configuration for the Rust replay. Raw replay archive: artifact `74eb262e-053d-4713-8b00-f3f24b2a0b42` (SHA-256 `a2d24d8b3da6f837d953e8fbfc1f583a4d77bb1c869e81a2d2d5f57d4463749a`); shared config artifact: `3efa98b1-26ee-4e46-83ad-7c2bd918d031` (SHA-256 `a95f714626a4a7ad73ea78c7a0f579aa09dd06ea7a8da922b8003a3b231bbb06`). The archive was not available to this author through the artifact reader in this turn, so this records the designer's reported results rather than claiming independent native replay here.

Reported original replay commands:

```sh
g++ -std=c++17 -Wall -Wextra -Werror probe.cpp \
  $(pkg-config --cflags --libs modsecurity) -o probe
./probe shared.conf inputs.txt >native.stdout 2>native.stderr
python3 check_observations.py
```

Reported minimal probe command: `./probe shared.conf minimal-input.txt`.

For `/menu?fruit=pear#harvest`, native reported `REQUEST_URI=/menu?fruit=pear`, `QUERY_STRING=fruit=pear`, `REQUEST_FILENAME=/menu`, `REQUEST_BASENAME=menu`; raw URI retained the full input and request line was `GET /menu?fruit=pear#harvest HTTP/1.1`. For `/menu#harvest`, semantic URI and filename were `/menu`, query empty and leaf `menu`, while raw URI/line retained `#harvest`. The native schedule also covered fragment-free/query-free controls and fresh transactions, direct predicates, retained message expansion, TX captured before the later reader, TX saved readback, and a phase-2 reader. The reporter states seven ordered fresh transactions and all public stage returns were 1; caller bytes were unchanged.

### Rust evidence and repair

The shared source of truth is `Request::uri_semantic`, with path/query helpers derived from it. Direct scalar resolution and macro expansion of `REQUEST_URI` now use the same projection; `REQUEST_URI_RAW` and `REQUEST_LINE` remain based on original borrowed bytes. The initial Rust regression exposed a real second path: scalar resolution excluded the fragment, but retained expansion and TX used the unprojected URI. Both now use the shared semantic projection.

Regression: `crates/modsec/tests/request_variable_rules.rs::uri_fragment_projection_is_fresh_across_matching_transactions_and_later_phase`. It exercises suffix and control requests in fresh transactions, direct scalar resolution, raw fields, TX values captured at phase 1, retained message bytes, and a later phase reader. Rust command:

```sh
cargo test -p modsec --test request_variable_rules --locked
```

On revision `7d145f0793ecd8a1636a046ebd645d9b902e251e`, focused target passed (29 tests). Full workspace test, Clippy, nightly fmt check, and clean locked build with `RUSTFLAGS='-D warnings'` passed on final code revision `4eeca05ba1174b66a4991a51ff8e78242b03ba82`. This is a narrow ordinary URI matrix, not proof of complete URI compatibility.

## 中文

### 参照证据

设计成员 `agent-3424` 报告使用未修改的已安装 v3.0.17 公共 C++17 API，并通过 `pkg-config modsecurity` 确认版本 3.0.17；Rust 重放采用相同物理规则、阶段及日志配置。原始重放归档：artifact `74eb262e-053d-4713-8b00-f3f24b2a0b42`（SHA-256 `a2d24d8b3da6f837d953e8fbfc1f583a4d77bb1c869e81a2d2d5f57d4463749a`）；共享配置 artifact `3efa98b1-26ee-4e46-83ad-7c2bd918d031`（SHA-256 `a95f714626a4a7ad73ea78c7a0f579aa09dd06ea7a8da922b8003a3b231bbb06`）。本轮作者无法通过 artifact 读取工具取得归档，因此这里记录设计成员报告的结果，不声称作者亲自重放了原生端。

报告中的原始重放命令：

```sh
g++ -std=c++17 -Wall -Wextra -Werror probe.cpp \
  $(pkg-config --cflags --libs modsecurity) -o probe
./probe shared.conf inputs.txt >native.stdout 2>native.stderr
python3 check_observations.py
```

报告中的最小探针命令：`./probe shared.conf minimal-input.txt`。

原生端报告称 `/menu?fruit=pear#harvest` 得到 `REQUEST_URI=/menu?fruit=pear`、`QUERY_STRING=fruit=pear`、`REQUEST_FILENAME=/menu`、`REQUEST_BASENAME=menu`；原始 URI 保留完整输入，请求行是 `GET /menu?fruit=pear#harvest HTTP/1.1`。`/menu#harvest` 的语义 URI 与文件名为 `/menu`，查询为空、叶名称为 `menu`，而原始 URI/请求行仍保留 `#harvest`。原生执行序列还包括无片段/无查询对照、新事务、直接谓词、保留消息展开、阶段一捕获的 TX、TX 读取及阶段二读取。报告称七个有序新事务的全部公开阶段返回值均为 1，调用者字节未改变。

### Rust 证据与修复

统一投影由 `Request::uri_semantic` 提供，路径和查询均基于此方法。直接标量解析及 `REQUEST_URI` 宏展开现在使用同一语义投影；`REQUEST_URI_RAW` 与 `REQUEST_LINE` 继续保留原始借用字节。初始 Rust 回归发现第二条不一致路径：标量解析排除了片段，但保留消息展开和 TX 使用了未投影的 URI。现已统一修正。

回归测试：`crates/modsec/tests/request_variable_rules.rs::uri_fragment_projection_is_fresh_across_matching_transactions_and_later_phase`。它覆盖带后缀和对照输入的新事务、直接标量、原始字段、阶段一 TX、保留消息字节及后续阶段读取。Rust 命令：

```sh
cargo test -p modsec --test request_variable_rules --locked
```

revision `7d145f0793ecd8a1636a046ebd645d9b902e251e` 的定向目标通过（29 项）。最终代码 revision `4eeca05ba1174b66a4991a51ff8e78242b03ba82` 的 workspace 测试、Clippy、nightly fmt 检查及 `RUSTFLAGS='-D warnings'` 锁定干净构建均通过。该证据仅覆盖有限的普通 URI 矩阵，不代表完整 URI 兼容性。
