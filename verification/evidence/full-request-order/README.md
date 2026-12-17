# Ordinary FULL_REQUEST header serialization (T-2602)

## Scope and result

Baseline: `4e14aaa924e676723ae29ed6d31478300bbbed3e`.
Original public counterexample: PR #1248 comment 7823337772, integrated discovery
SHA `6e371ff253010e67ac61b2b23f8cb6279dc41599`. Earlier phase-publication
receipts in that discussion remain applicable; they were read, not repeated.

The original POST /garden HTTP/1.1 has body `x` and host-supplied headers:
`Host: garden.test`, `X-Garden: x`, `Content-Type: text/plain`,
`Content-Length: 1`. Native produces:

```text
Host: garden.test
X-Garden: x
Content-Length: 1
Content-Type: text/plain


x
```

Both aggregate lengths are 76; baseline Rust places Content-Type before
Content-Length. Removing X-Garden restores agreement (three-header control).

`cases.tsv` retains 32 labelled in-memory transactions: the original, the
smaller control, all 24 permutations of the original (one intentional original
duplicate for a fresh transaction label), three fresh 12-header garden/fruit
variants reaching the initial dictionary growth boundary, empty/single-header
boundaries, and an ordinary repeated X-Flower header. Bodies are inert text and
Content-Length values are correct. No traffic, credentials, malformed headers,
detector checks, archives of incident data, instrumentation or policy overrides.

Both clients load `rules.conf` once and reuse it across all labelled transactions.
Nine pass/log messages per transaction observe phase 1/2/5 direct values,
macro values and subsequent TX readback for FULL_REQUEST and its length.
`native.txt`, `rust-before.txt`, `rust-after.txt` contain losslessly hex-encoded
synthetic logdata, with label and rule association. Native public stage returns
are checked for success; Rust stages must be Continue. Native default stderr
contains only the same synthetic rule logs and is not part of the comparison.

Baseline: 64/288 records differ, all header-order observations. Fixed:
288/288 records agree. The permanent test also checks phase-one emptiness,
later retention, exact lengths, late-attachment error, caller-borrowed body and
header pointer preservation, physical host order, and unchanged standalone
whole-collection and selected-header projections. No existing assertions removed.
Initial test compilation failed on a private import; the public re-export fixed
it before either baseline/fixed observation run.

## Released implementation and design

The three relevant released files were compared byte-for-byte to Appendix A's
tarball: all match. Archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Package version: 3.0.17. Public runtime `ModSecurity::whoAmI()`:
`ModSecurity v3.0.17 (Linux)`. Native compiler: GCC 14.2.0; Rust 1.100.1.

* `src/transaction.cc`: phase-two assembly iterates
  `m_variableRequestHeaders.resolve(&l)` and appends two LF bytes and body.
* `src/anchored_set_variable.cc`: constructor reserves 10; set emplaces physical
  occurrences; resolve prepends every dictionary occurrence to its result.
* `headers/modsecurity/anchored_set_variable.h`: unordered_multimap uses an
  additive case-folded name hash and case-insensitive equality.

Consequently order is the reverse of GNU dictionary traversal, not insertion
order, alphabetical order, or a Content-Type/Content-Length special case.
The repair uses the existing safe `collection_order::indices` policy through
`header_indices`, already used for rule-facing headers. It changes only aggregate
serialization, not selection, iteration, publication, lengths or host storage.
Existing fallback for unrepresentable collection growth is preserved. The model
is explicitly the selected 64-bit GNU policy, not a portable C++ ordering claim.
No dependencies or unsafe/FFI code/contracts changed. Assembled bytes can
indirectly reach existing operator/transformation consumers; Driver was alerted
for §6.4 inventory assessment. This ordinary comparison is not Safety evidence.

## Reproduction and separate checks

From repository root:

```sh
d=verification/evidence/full-request-order
g++ -std=c++17 "$d/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2602-native
/tmp/t2602-native "$d/rules.conf" "$d/cases.tsv" > /tmp/t2602-native.txt 2>/tmp/t2602-native-log.txt
cmp "$d/native.txt" /tmp/t2602-native.txt
cargo test -p modsec --test request_body_contracts --locked --offline full_request_order::ordinary_aggregate_order_matches_released_reference -- --exact --nocapture
cargo test -p modsec --test request_body_contracts --locked --offline full_request::preattached_ordinary_body_does_not_publish_aggregate_before_phase_two -- --exact
cargo test -p modsec --test request_body_contracts --locked --offline full_request::bodyless_aggregate_is_retained_in_logging_and_late_body_attachment_is_rejected -- --exact
cargo test -p modsec --test phase1 --locked --offline three_independent_transactions -- --exact
cargo build -p modsec --locked --offline
cargo +nightly fmt --all -- --check
cargo clippy -p modsec --all-targets --locked --offline -- -D warnings
```

The test compares all retained native records, not just a single golden
aggregate. Baseline output was extracted from its failing run, before the
source repair. Fixed output was extracted from its passing run. Formatting
initially failed; formatting was fixed and only fmt was rerun immediately,
successfully. Exact-head clean-checkout build/tests/fmt/Clippy receipts are
recorded separately on the PR; no broad workspace or detector tests authorized.

Limits: measured headers, ordinary ASCII names/values, valid text bodies,
HTTP/1.1, phases 1/2/5 and existing selected GNU ordering policy only.
This is not exhaustive compatibility, other standard library portability,
audit/response serialization, unusual encodings, body access policy variants,
security testing or a §6.4 safety conclusion. Gap remains open pending
independent confirmation and for earlier unverified scope.

## 中文说明

本次仅用普通、合法的内存合成 POST 事务进行离线功能对照。
原反例有四个请求头和单字节正文 x；原版把 Content-Length 放在
Content-Type 之前，Rust 基线保持输入顺序，两端长度均为 76。
删除 X-Garden 后三请求头控制项一致。保留 32 个有标签的事务，涵盖
24 种排列、新的 12 请求头园艺变体、空及单请求头边界和重复普通头。
基线 288 条记录中 64 条不同，修复后 288 条均一致。

发布源码表明聚合值使用字典 resolve 的逆遍历顺序；修复复用已有安全
Rust 顺序模型，不识别特定头名，不改变宿主借用、物理顺序、选择、
公布时机或长度。永久测试还断言直接值、宏、TX 回读、阶段保留、
跨事务隔离和迟附加正文错误。证据、输入与上述复现命令均已保留。
未运行工作区或检测测试，无流量、插桩、依赖及 unsafe 修改。
范围限于本文合成输入和选定 GNU 模型，不能据此宣称全面兼容或内存
安全；独立复验及更广范围仍待确认。
