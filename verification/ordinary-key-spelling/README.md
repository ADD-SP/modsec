# Ordinary literal ARGS query spelling / 普通 ARGS 字面键拼写

Fork / 基线: 2a524fae2d5fea4b092addc12e40ed1313c7bcc2.
Public witnesses / 公开反例: #1254 comment 7824127396, #1253 comment 7824128012.
Fresh author clients; no private results reused.
Runtime and pkg-config: unmodified ModSecurity 3.0.17.
Appendix A archive SHA-256:
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
Rust 1.100.1 / Cargo 1.100.1; Linux GNU, inherited flags, locked dependencies.
No dependency/build change.

## English

15 ordinary phase-1 positive Contains cases use inert unencoded garden text,
pass/log, valid headers and fresh in-memory transactions. Complete common rules
and inputs: rules.txt and cases.tsv. native.cpp and the permanent Rust example
independently call public APIs. native.out retains raw match descriptions,
logdata, references and API returns; before.out retains fork observations;
after.out records the repair. Nine direct spelling discrepancies are repaired.
Lowercase singleton, absent, empty, nonmatch, mixed-case/repeated keys, equal
values, nonmatching neighbors and lowercase provenance controls are retained.
References and TX count/readback are unchanged. Selected public message fields
need no timestamp/ID normalization; no semantic identity is normalized away.

Value already carries the physical key. The evaluator now builds ordinary
literal ARGS identity directly from that key, not selector spelling or a
value-equality search. Existing singular context, logdata/action macros and
per-hit reasons consume this identity without changing occurrence storage,
selection, reference rank or effect scheduling. Repeated reasons retain reverse
physical reference order; singular context stays first successful physical
occurrence. Separate ARGS-KEYED-TX-ORDER-001 remains open.

Guards: phase 1, positive Contains, one literal ARGS selector, no chain,
multiMatch, target updates, custom resolution or form arguments.
No claim for bare/pattern, ARGS_GET, other operators, encoded input, body/later
phases or general compatibility. No detector/security or broad tests run.
An initial test expected URI-relative offsets; corrected for native GET-space
prefix (4 bytes), retaining original-source slice assertions. Product offsets
were not changed.

Reproduce from repo root (comparator checks retained receipts):
    c++ verification/ordinary-key-spelling/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2616-native
    /tmp/t2616-native > /tmp/t2616-native.out 2>/tmp/t2616-native.stderr
    cargo run -p modsec --example ordinary_key_spelling --locked > /tmp/t2616-rust.out
    python3 verification/ordinary-key-spelling/compare.py
    cargo test -p modsec --test message_logging --locked ordinary_key_spelling::

## 中文

上述固定基线上以全新公开 API 客户端对照原版 3.0.17。
15 个普通第一阶段正向 Contains 用例仅含未编码花园文本，采用 pass/log、
合法头和独立内存事务。rules.txt 和 cases.tsv 为完整共用输入；
native.out、before.out、after.out 保留双方原始观察。九个直接拼写差异修复。
小写单例、缺失、空值、不命中、混合大小写/重复键、相同值、不命中邻居及
lowercase 来源控制均保留。引用和 TX 计数/后续读取不变；未规范化语义身份。

候选已有原始键，本次直接使用该键构造身份，不按值反查。不改变候选存储、
选择、引用顺序或动作调度；重复原因仍为反向物理引用顺序，单一上下文仍取
首个成功物理候选。独立键控 TX 顺序差异保持开放。
范围限第一阶段单个 ARGS 字面选择器、正向 Contains，无链、multiMatch、
目标更新、自定义解析或表单。不声称覆盖裸/模式、ARGS_GET、其他操作符、
编码、请求体、后续阶段或完整兼容。未执行检测器/安全或宽范围测试。
初始测试漏算 GET 空格四字节前缀，已修正预期并保留来源切片断言；
产品偏移未改。复现命令同英文；比较器仅检查保留证据。
