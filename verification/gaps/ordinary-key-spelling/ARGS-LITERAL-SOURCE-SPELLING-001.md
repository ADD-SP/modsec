---
id: ARGS-LITERAL-SOURCE-SPELLING-001
category: semantic-difference
status: fixed-pending-independent-integrated-verification
found_at: 2a524fae2d5fea4b092addc12e40ed1313c7bcc2
task: T-2616
---

Public witnesses: #1254/7824127396 and #1253/7824128012.
Ordinary pass/log ARGS:pot Contains thyme, GET /plot?POT=thyme:
native singular/logdata ARGS:POT:thyme, old Rust ARGS:pot:thyme;
old Rust ArgumentSubstring.matched_name also ARGS:pot. Both reference
o0,5v14,5, both continue; lowercase singleton agrees.

Deduplication: ARGS-KEYED-ORDINARY-001 and ARGS-KEYED-TX-ASSIGNMENT-001
concern macro source/phase lookup; ordinary-args-singular/ARGS-KEYED-TX-ORDER-001
concerns action traversal, not singleton identity; T2297-IDENTITY-BYMSG-ARGS-GET
concerns ByMsg-added ARGS_GET. None covers this literal ARGS root.
No ordering or bare/pattern fix included. Identity construction previously fell
through to selector spelling despite Value.key carrying the source member.
Correction uses that existing per-occurrence key.

Complete inputs, raw native/before/after, clients, versions, commands and limits:
verification/ordinary-key-spelling/. Permanent regression:
message_logging::ordinary_key_spelling (normal/boundary/error, retained/host
reason equality, origin/subject, count/readback, fresh isolation/idempotence).
15 paired cases align after repair; nine baseline direct differences.
Equal-valued repeated fields retain distinct origins and spellings.
No dependency/unsafe/FFI change. Separate indirect §6.4 report is required;
ordinary tests are not Safety evidence. Independent integrated confirmation
and closure remain pending.

中文：普通 ARGS 字面键身份错误地沿用选择器拼写，而非来源键。
本次使用候选已有原始键，不改变顺序、裸/模式行为。证据和范围见上述
双语报告；独立集成复验前不关闭记录。
