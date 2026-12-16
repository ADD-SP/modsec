# T-1787 participating native measurements

Author-side native observation only, not independent verification. No repository edits, Rust execution, instrumentation, network requests or external transactions. Native v3.0.17 source/build unchanged; release archive SHA-256 matches mission. Public client compiled locally from native.cpp (no binaries included). Client uses retained Transaction::m_rulesMessages (rule ID, message, data); processURI arguments are URI, method, version. Offline transaction GET /fruit, no request body. Native stderr preserved without normalization. Only allowlisted nonsensitive environment details recorded.

## Reproduction
Extract at /tmp so this directory is /tmp/flag-evidence. Review native.cpp before compiling. commands.txt records commands. Compile via c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native-flag-client from /tmp/flag-evidence. Run /tmp/native-flag-client /tmp/flag-evidence/fixtures/*.conf > native.raw 2> native.stderr. Generator is optional: exact fixtures are retained. Use these exact physical .conf files for Rust before/after, not separately reconstructed strings. fixtures.sha256 binds bytes. The client reads each physical file for load(text,reference) and passes the identical path to loadFromUri on fresh rulesets. Both public APIs agree for every fixture.

156 fixtures, 312 actual loads: 168 accept and execute, 144 reject with raw parser diagnostics. Fresh engine transaction per accepted load. All accepted transactions returned 1 for connection, URI and request-header processing. Each of four declarations has the same acceptance results: SecRule, SecAction, SecDefaultAction then SecRule, SecRuleUpdateActionById after SecRule. Configuration and rule ID are in each file. Native.loaded count is not interpreted as a rule count.

## Bounded observations
* log/nolog, uppercase and mixed case accepted. Leading space/tab after action separator accepted.
* log:feijoa / nolog:feijoa rejected, as are bare-colon, quoted-empty, space-before-colon and space-after-colon variants.
* A final space after the flag before closing action-list quote rejects. This does not imply whitespace before a comma always rejects (not measured).
* msg:'feijoa' and logdata:'feijoa' accepted; bare msg/logdata and quoted-empty values rejected. Ordinary labels controls produce message feijoa, data guava on rule 978101.
* Ordinary SecRule/SecAction/default action order nolog,log,msg:'feijoa',logdata:'guava' emits one retained message; reverse log,nolog suppresses it.
* Update clauses accept both valid orderings but observed original message guava persists and nolog does not suppress the original retained message. This is evidence of update behavior only, NOT a request to alter unrelated metadata/update semantics. Preserve original configurations and raw data.
* Bare log on SecAction without a msg yields zero retained messages, whereas equivalent ordinary SecRule/default fixtures yield a retained empty message. Do not infer rejection from zero messages.

## Sources, checks and limits
Local source license: Apache-2.0 (provenance.txt). Upstream scanner explicitly recognizes case-insensitive bare log/nolog tokens; msg/logdata take colon predicates. No dependencies were added or changed: this is a supplied reference installation, not production admission. No advisory/security testing performed; this work makes no advisory-clean claim. Source archive and runtime version/linkage recorded. No production libmodsecurity use. This artifact contains only source, fixture, command, provenance and raw evidence files.

The originally cited public review fixture has not been supplied verbatim at measurement time; rule__log_label.conf is a direct bounded reproduction, not a claim of byte-identical original review input. Rust before/after and same-physical-file paired execution remain the assigned author's work. No broader parity or closure claim, no engine tests/Clippy/fmt results claimed. No project-authored unsafe changes: indirect §6.4 impact must be assessed from the author's actual diff, not from this native-only scratch measurement.

## 中文摘要
仅为参与设计者的原版 v3.0.17 本地测量，不是独立复验。156 个合成水果标签配置，通过两个公开加载接口实际加载 312 次；168 次接受并执行，144 次拒绝。四种声明的接受结果一致。log/nolog 为不带参数、大小写不敏感的标志；带冒号（包括空后缀）的变体拒绝。前导空格或制表符接受；本次测得结束引号前的尾随空格拒绝。msg/logdata 的非空水果标签接受，裸名称及引号空值拒绝。普通规则、SecAction、默认动作的末次 log/nolog 顺序影响日志；更新动作仍保留原日志与消息，不能将普通规则结论直接外推到更新语义。
保留原始配置、C++ 源码、环境、命令、完整原始结果；请两端读取 fixtures 中同一个物理文件。没有修改仓库、运行 Rust、插桩、网络流量或外部目标。原始公开评论全文尚未提供，不能声称本目录的反例与其逐字一致。无全面兼容或差距关闭声明。
