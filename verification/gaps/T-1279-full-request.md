# T-1279 — FULL_REQUEST aggregate publication

- **Category/status:** functionality gap; implementing (first-stage evidence)
- **Reference:** unmodified local ModSecurity v3.0.17, runtime/package 3.0.17; designer receipt artifact `9a86d743-7153-489f-96a9-a552b1e51310` (SHA-256 `089df7a0562b6739abbfec28460eb8bd044313e0a16a420ed1e17cb476767f81`).
- **Synthetic input:** `processURI("/apple", "POST", "1.1")`; ordered headers `apple: pear`, `Content-Type: text/plain`; body `fig` (3 bytes). No credentials, external traffic, or real request data.
- **Observed native behavior:** before `processRequestBody`, both aggregate values are empty. After publication, `FULL_REQUEST` is the exact byte string `apple: pear\nContent-Type: text/plain\n\n\nfig` (42 bytes); `FULL_REQUEST_LENGTH` is ASCII `42`. With no body, the aggregate ends in three LF bytes and is 39 bytes. Reversing the header insertion order reverses the aggregate lines. No request line or CR bytes are included. A fresh transaction using the same rules reproduces the same aggregate. With request-body access disabled native skips phase-two markers entirely; this host API currently has no equivalent request-body-access setting and that behavior is outside this patch.
- **Implementation:** reserve both standard identifiers, resolve lazily after a body value is attached, format byte-preserving `name: value\n` lines in input order followed by `\n\n` and body bytes, and expose the aggregate byte length. Before body publication expose an empty scalar, not zero.
- **Local repro/test:** `cargo test -p modsec --test full_request --locked`; `cargo test -p modsec --lib --locked`. Rust tests cover phase-one unavailability and phase-two length/content matches. Native executable client and full raw outputs are retained in the referenced artifact; Rust-side evidence does not claim independent verification.
- **Limitations:** request-body-access-off phase skipping is not represented by this API; native runtime case has not been independently rerun by this author. Keep open until independent comparison and permanent broader boundary regression are recorded.

## T-2591 extension — phase-local aggregate publication

- Discovery SHA: `9d321054c76d5d43c229c3eb0a7e01832d3c4030`.
- Category/status: semantic difference; fixed locally, independent confirmation pending.
- Fresh ordinary paired clients first established agreement for REQUEST_LINE,
  REQUEST_PROTOCOL and method/URI/query controls (90 retained observations).
  Authorized fallback then exposed early FULL_REQUEST / FULL_REQUEST_LENGTH
  publication when the Rust host preattaches a body, including an empty body.
- Native phase-one values are empty; baseline Rust GET values are ordered header
  text and `60`; POST likewise reports header text and `60` (phase-one body is hidden).
  Phase-two POST aggregate length is `64`; its actual body bytes replace the
  baseline's early empty-body view. Full exact before/after records, rules and
  clients: `verification/evidence/ordinary-request-metadata/`.
- Root cause: aggregate availability was inferred from host body attachment,
  despite phase-one replacing an attached body with an empty borrowed slice.
  Later bodyless evaluation also lost the phase-two publication fact.
- Fix: a safe, private phase-snapshot publication hint separates aggregate
  availability from body attachment. Phase one suppresses publication; phase
  two publishes it and subsequent phases retain availability even with no body.
  Standalone RequestVariables remains host-defined. No scheduling or body
  policy changes. No dependency/FFI/unsafe objects or contracts changed.
- Fixed aggregate paired output agrees for all 36 retained observations.
  Permanent regressions in `request_body_contracts::full_request` check direct,
  interpolated, assigned and retained values, borrowed-body preservation,
  bodyless logging, empty-header boundary and late-body attachment rejection.
- Limits and reproduction commands are in the evidence README. Original gap
  remains open for independently unconfirmed/out-of-scope portions; this report
  does not close it or claim broad compatibility.

### 中文补充

本次先用新的公开 API 客户端验证普通请求行、协议及方法/URI/查询控制项，
90 条保留消息观察一致，因此未重复修改这些功能。后备范围发现：宿主提前附加
请求体时，Rust 在第一阶段过早公布完整请求头文本及长度；原版此时为空。
私有阶段快照提示将公布时机与宿主附加数据分离，第二阶段及之后保留公布状态。
修复后 36 条聚合观察一致。证据目录包含合成输入、双方原始输出、客户端及复现
命令。未涉及流量、安全检测、官方用例、依赖、FFI 或 unsafe；独立复验仍待完成。

## T-2602 extension — aggregate dictionary byte order

- Category/status: semantic difference; repaired locally, independent
  confirmation pending. Original gap remains open.
- Public discovery: PR #1248 comment 7823337772 at integrated SHA
  `6e371ff253010e67ac61b2b23f8cb6279dc41599`; reproduced at task fork
  `4e14aaa924e676723ae29ed6d31478300bbbed3e`.
- Original sufficient counterexample: POST /garden HTTP/1.1; body `x`;
  ordered Host: garden.test, X-Garden: x, Content-Type: text/plain,
  Content-Length: 1. Native serializes Host, X-Garden, Content-Length,
  Content-Type; baseline Rust serializes insertion order. Both lengths 76.
  Removing X-Garden yields agreement, not a claim of global minimality.
- Root cause: released transaction.cc builds FULL_REQUEST from
  AnchoredSetVariable::resolve, which reverses reserved unordered_multimap
  traversal. Host insertion order is not generally the same.
- Repair: reuse existing safe byte-oriented GNU collection-order model only
  for FULL_REQUEST. No name-specific swaps, host reordering, selection changes,
  publication/length changes, dependency or unsafe edits. Indirect operator/
  transformation consumer inventory referred to Driver under §6.4.
- Evidence and permanent inputs: `verification/evidence/full-request-order/`.
  Native/baseline/fixed records cover 32 ordinary labelled transactions,
  24 permutations, smaller control, fresh 12-header growth variants, repeated
  ordinary header and empty/single-header boundaries. 64/288 baseline
  records differ; fixed 288/288 agree. Test:
  `request_body_contracts::full_request_order::ordinary_aggregate_order_matches_released_reference`.
  README records exact commands, source/runtime provenance, limitations and
  separate check handling. Current patch does not close broader gap scope.
- Fixed commit: the Git commit introducing this T-2602 section (resolvable from
  its file history); exact validation/review head recorded on the associated PR.

### 中文补充：请求聚合字节顺序

公开原反例在任务基线复现：四个合法请求头的聚合顺序不同，长度仍为
76。删除 X-Garden 后一致。根因是原版聚合使用哈希字典 resolve 的
逆遍历，不是宿主输入顺序。修复仅复用已有字节顺序模型，保留借用、
选择、阶段公布和长度。32 个普通标签事务的 288 条记录中，基线
64 条不同，修复后全部一致；证据目录保留输入、双方输出、命令及限制。
独立复验尚待完成，原 Gap 不关闭，也不构成安全或全面兼容证明。
