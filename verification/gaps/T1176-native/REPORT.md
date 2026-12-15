# T-1176 native measurement / 原版实测

Author paired evidence; independent confirmation pending.
Measured locally on 2026-12-15; unchanged installed public ModSecurity v3.0.17.
No repository edits, instrumentation, security testing, external traffic, or production integration.
Only synthetic in-memory transactions and ordinary phase-3 pass/log fruit metadata.

## Reproduce

Unpack this archive into `/tmp` to restore `/tmp/T1176-native`.
Run `bash /tmp/T1176-native/reproduce.sh > /tmp/T1176-native/native.stdout 2> /tmp/T1176-native/native.stderr`.
Run `bash /tmp/T1176-native/reproduce-separate.sh`.
Both scripts compile with `g++ -std=c++17 -Wall -Wextra -Werror` and
`$(pkg-config --cflags --libs modsecurity)`. Both compilation and executions returned 0.
The preserved executables are `client` and `separate-client`; source is included.
Use the actual included `rules.conf`, `msg.conf`, `logdata.conf`, `tag.conf` paths for Rust comparison;
do not reconstruct or silently substitute another config. No includes or external configuration.
SHA256 manifests record exact inputs; no normalization applied to stdout. Stderr contains
native default warning logs with nondeterministic unique IDs; retained stdout fields are plain data,
not reconstructed from formatted logs.

## Conditions and results

One shared loaded ruleset per executable invocation, five fresh transactions in order.
Each: processConnection(local synthetic addresses), processURI("/other", METHOD, "HTTP/1.1"),
processRequestHeaders, processRequestBody, add exactly one `X-Fruit` immediately before
processResponseHeaders(200,"HTTP/1.1") (except absent case: no response fields).
Every phase/attachment return was 1; each config loaded 4 rules; zero retained records before phase 3.
Public ordered `tx.m_rulesMessages`: report `m_rule.m_ruleId`, `m_message`, `m_data`, `m_tags`
independently, byte count and hex included. No callback installed; original default logging preserved.
No later phases called. Connection API invocation does not perform network communication.

Initial `rules.conf` exactly matches the original published e5692bdfc90abaa89f209add623a668441722eb1
Rust regression rule text: plum -> msg `plum`, data `fruit=plum`, tag `fruit:plum`;
fresh peach -> `peach`, `fruit=peach`, `fruit:peach` (id 52720).
Literal POST -> three `literal` (52721); absent PUT -> `absent=`, `absent=`, `absent:` (52722).
Nonmatching PATCH /other -> zero records. URI /other is explicit here whereas original Rust
matching cases used their default URI; all selected matching rules target REQUEST_METHOD.

After author coordination, also ran each metadata action in isolation using author's revised
apple/pear and `fruit=` / `fruit-` labels. Separate configs share rule IDs 52720–52723,
with only msg OR logdata OR tag action per ordinary rule:

| case | method / attached X-Fruit | msg.conf m_message | logdata.conf m_data | tag.conf sole m_tags value |
|---|---|---|---|---|
| match | GET / apple | fruit=apple | fruit=apple | fruit-apple |
| fresh | GET / pear | fruit=pear | fruit=pear | fruit-pear |
| literal | POST / apple | literal | literal | literal |
| absent matching rule | PUT / no field | fruit= | fruit= | fruit- |
| nonmatch | PATCH / apple | no record | no record | no record |

First four cases each retain exactly one record; nonmatch none. Unspecified m_message/m_data are
empty strings; absent tag action leaves zero tags. Rule 52723 targets URI /fruit, never matches
our /other URI. This is a nonmatch control, not a claim about default URI behavior.

## Paired Rust replay

The permanent test `retained_metadata_interpolates_attached_response_header_member` loads the exact physical `msg.conf`, `logdata.conf`, and `tag.conf` via `Engine::load_file`, not reconstructed text. It evaluates phase 3 with `/other`, attaches one synthetic `X-Fruit` response field in the borrowed request before phase-3 execution, and separately checks matching apple, fresh pear, literal POST, absent member on matching PUT, and PATCH nonmatch. Outputs match all corresponding native observations above. Rust command: `cargo test -p modsec --test rule_messages --locked retained_metadata_interpolates_attached_response_header_member -- --exact`; broader affected target: `cargo test -p modsec --test rule_messages --locked` (70 passed). Native reproduction uses `bash reproduce-separate.sh`; all three preserved raw stdout/stderr outputs are from the archived runner. Rust regression records assertions, not a second output transcript.

The APIs differ in mechanics: ModSecurity attaches with `addResponseHeader` after request-body processing; Rust borrows the header on `Request` before construction and invokes the public response-header phase. Both expose the field at the response phase boundary. Evidence is ASCII only and does not establish arbitrary byte values or all attachment lifetimes. Environment is recorded in `environment.txt`; source/config provenance and raw outputs are preserved alongside this report. Build, tests, Clippy, and formatting are tracked independently; this verification run covers the two commands above only.

## Provenance / limitations

`environment.txt` records OS, compiler, pkg-config, runtime library resolution, component config,
archive and installed-library hashes. Runtime whoAmI and pkg-config both report 3.0.17.
Archive SHA256 matches mission f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
930 source/header/grammar/license/changelog/build-input files compared with the tar archive:
no differences. This does not establish a reproducible-binary proof of the installed library.
Bundled configure log has stale development display v3.0.16-70-g19257539; recorded verbatim,
not used to override pkg-config/runtime/archive v3.0.17 identity.
`reference-configure-arguments.txt` preserves existing build flags. Optional components and
runtime dependencies retained in environment. No official test suite executed in this narrow task.

Source/license/advisory check: local original LICENSE is Apache-2.0; copied LICENSE and
SECURITY.md. Published advisory references from packaged CHANGES (v3.0.17/v3.0.16/v3.0.15)
are preserved verbatim; no advisory reproductions attempted. No online refresh performed
under offline-only scope, so this is not a complete current advisory inventory. No Rust dependency
changes, cargo audit/deny, Rust build/tests/Clippy/fmt or production FFI performed.

Results establish only these ASCII synthetic attached/absent fields at phase 3. They do not
establish non-UTF8 behavior, callback borrowing, arbitrary variables, duplicate fields, case folding,
request controls, full empty-vs-absent behavior, later mutation/lifetime, or general compatibility.
The author must run the Rust side against the same included physical config(s), align input URI,
methods and attachment timing, preserve paired raw results and add permanent regressions.
Track build/tests/Clippy/fmt independently: a later formatting failure does not invalidate an earlier
successful test run; fix and rerun affected checks, retaining command/revision/config/scope/outcome.

中文摘要：仅测未修改的原版公开 C++ API，非独立复验，未测 Rust。三个元数据动作分别测量：
apple/pear 值正确展开；匹配但响应成员缺失时展开为空；字面量不变；非匹配不保留消息。
完整源代码、可执行客户端、同一物理配置、逐字段原始结果与环境均已保存；仅限离线合成果实标签。
