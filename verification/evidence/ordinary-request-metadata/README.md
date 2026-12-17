# Ordinary request metadata and aggregate publication

Scope: fresh public-API clients, synthetic in-memory origin-form garden requests only.
Baseline Rust: `9d321054c76d5d43c229c3eb0a7e01832d3c4030`.
Reference: installed, unmodified ModSecurity 3.0.17 (`pkg-config --modversion modsecurity`:
`3.0.17`). Released `src/transaction.cc` assembles the aggregate immediately before
phase-two evaluation, not at body attachment. No instrumentation, traffic, corpus,
policy override, target scheduling change, dependencies or unsafe changes.

## Inputs and observations

Both clients load identical rule text once per run and create GET / POST / GET
transactions in order. GET uses `/garden?flower=iris&color=blue`, version `1.1`,
zero body bytes; POST uses `/garden?flower=rose&color=red`, version `1.0`,
body `rose`. Ordered ordinary headers are `Content-Type: text/plain`,
`Content-Length: 0` or `4`, and `X-Garden: rose`. Rust attaches even the empty
body before phase one; native appends the POST body before phase one. Both are
ordinary public host inputs with correct lengths.

The rules use pass/log and unconditional matching of one scalar at a time.
Each records direct MATCHED_VAR and interpolated scalar bytes, and assigns the
scalar to TX. Observations are printed after phases 1, 2 and 5, including all
previously retained messages. IDs associate observations with variables/phases;
message and data fields are losslessly hex encoded. This is synthetic output,
not real request data. No nondeterministic field is included.

* Metadata: all 90 retained-record observations agree on the baseline. REQUEST_LINE,
  REQUEST_PROTOCOL, REQUEST_METHOD, REQUEST_URI and QUERY_STRING direct and
  interpolated values remain consistent across phases and isolated transactions.
  No metadata implementation edit was justified.
* Fallback aggregate: 36 observations each; baseline differs. In phase one native
  FULL_REQUEST and FULL_REQUEST_LENGTH are empty, but Rust publishes header text
  and a length (60 for both GET and POST; phase-one body bytes are hidden). Those incorrect early messages stay
  retained in later snapshots. Phase-two and phase-five newly emitted values agree.
* With the safe phase-local publication fix, all 36 observations agree
  (`rust-aggregate-after.txt`). Pre-publication TX assignments are empty;
  later assignments and messages contain exact ordered bytes and lengths.
* Permanent named Rust tests additionally check bodyless late-phase retention,
  no headers (aggregate two LF bytes), preattached empty body, multiple isolated
  transactions, rejection of late body attachment, and preservation of the
  caller's borrowed body.

Raw files ending `rust-aggregate.txt` are the failing baseline, not a current result.
Native results are successful public API return values (1); Rust results are
`Ok(Continue)`. Load reports are native rule counts and Rust successful load.

## Reproduction

From the repository root:

```sh
d=verification/evidence/ordinary-request-metadata
g++ -std=c++17 "$d/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2591-native
/tmp/t2591-native "$d/metadata.conf" > /tmp/native-metadata.txt 2>/tmp/native-synthetic-log.txt
/tmp/t2591-native "$d/aggregate.conf" > /tmp/native-aggregate.txt 2>>/tmp/native-synthetic-log.txt
cargo run -p modsec --locked --offline --example ordinary_request_metadata -- "$d/metadata.conf" > /tmp/rust-metadata.txt
cargo run -p modsec --locked --offline --example ordinary_request_metadata -- "$d/aggregate.conf" > /tmp/rust-aggregate.txt
python3 "$d/compare.py" /tmp/native-metadata.txt /tmp/rust-metadata.txt
python3 "$d/compare.py" /tmp/native-aggregate.txt /tmp/rust-aggregate.txt
```

The native default log sink emits only these synthetic rule messages on stderr;
comparison uses retained public records on stdout. Earlier confirmed metadata
evidence is reused, not re-executed solely for a later formatting change.
Build, named tests, formatting and Clippy receipts are separate in the PR/check
report at the tested full SHA.

Limits: ordinary HTTP/1.0 and HTTP/1.1 numeric host version arguments, literal
garden queries, plain ordered headers, ordinary text body and phases 1/2/5 only.
No explicit line overrides, unusual encodings, malformed inputs, body policy
variants, response semantics, detector/security tests, official/archived cases,
external traffic or whole-suite execution. The public standalone
RequestVariables host snapshot contract is unchanged; only transaction evaluation
views gain the phase-local publication override. Independent confirmation pending.

## 中文范围、结果与复现

本目录仅使用内存中的普通合成 GET/POST/GET 事务：GET 为
`/garden?flower=iris&color=blue`、版本参数 `1.1`、空请求体；
POST 为 `/garden?flower=rose&color=red`、版本参数 `1.0`、请求体 `rose`。
请求头按上述顺序提供，Content-Length 正确。每次只加载一次规则并复用规则集，
在阶段 1、2、5 后记录全部保留消息。消息及数据以十六进制无损表示。

基线为上述完整 SHA；原生参考为未修改的 3.0.17。普通请求行、协议、方法、
URI 和查询串的直接/插值观察共 90 条一致，无需修改。后备范围的聚合变量
在基线第一阶段不一致：原版为空，Rust 为请求头文本及长度 60（POST 此时也隐藏
请求体）。修复阶段快照公布时机后，36 条聚合观察全部一致。POST 第二阶段实际
聚合长度为 64。永久回归还涵盖无请求体后续日志、空请求头边界、事务隔离、
保留消息不变、借用请求体不变及过晚附加请求体报错。

上方命令可从仓库根目录复现；标准输出中的规则 ID 和消息字段用于比较，
原生日志输出只含合成消息。构建、逐个命名测试、格式化和 Clippy 的命令与结果
分别记录在 PR/检查报告。已确认的未受影响结果不为格式变更而重复执行。
本次未涉及显式请求行覆盖、异常输入、请求体策略变体、响应语义、安全检测、
官方或历史用例、外部流量及全套测试；独立 RequestVariables 宿主快照契约不变。
独立复验待完成，不据此宣称全面兼容。
