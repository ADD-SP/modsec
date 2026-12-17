# Participating author comparison: ordinary URL-encoded form

This is author-side source-built public-API QA, not independent verification.
No product edits or commits; no servers, network transaction traffic, upstream
changes, policy variants, hooks, or instrumentation. Scope is exclusively
CRS v4.31.0 test ordinal 0, test_id 1, stage 0 in REQUEST-920/920420.yaml.
Identifiers below are verification provenance, not production special cases.

## Identity and safety screening

- Historical mounted endpoint: b89299cfadfd5285fc33b4433b5ee2bbbef4adfd.
- Assigned endpoint: 6907992099217c43808b291374b9a6d70a0b0ede.
- Native runtime: ModSecurity v3.0.17 (Linux), pkg-config 3.0.17,
  prefix /usr/local. Native release source archive SHA256:
  f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
- Local CRS archive /tmp/crs-4.31.0.tar.gz SHA256:
  e3e97e79466a68fac2648ed9058c8780bc87be28b084322fa53886ffd5567ce0.
  Archive prefix identifies af4996c059bb1bdfc269f685b5c816d33027f242;
  the selected fixture and all 28 fixed-profile include files match archive bytes.
  This is local archive evidence, not fresh remote attestation.
- Selected fixture file SHA256:
  ffdf38c1eb011a1f0b848341ca3af862bb0c87892c9eed58a5578e833ef58ac7.
- Trusted profile length 2165, SHA256:
  0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165.
- Screened only first test/stage: ordinary POST / HTTP/1.1, four inert headers,
  body test=value; no actions, hooks, external resource instruction or response.
  Its sole original assertion excludes message 920420. No other examples examined.
- Rust 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1,
  C++ Debian 14.2.0-19. Inherited Cargo settings unchanged. No environment dump.

## Inputs and execution

Clients retain all original explicit headers in source order, URI, method,
protocol, destination and exact body. They do not synthesize Content-Length.
Native numeric processURI version 1.1 corresponds to Rust HTTP/1.1.
One transaction each; connection, request headers, request body, logging phases.
No response supplied by this original; no invented response phases.
Native explicit URI/append calls map to Rust borrowed Request input.
Client source, manifests, generated scratch lockfiles and raw results included.
Scratch locks have no added/changed external package versions/checksums relative
to the repository Cargo.lock. Initial unpinned scratch runs were superseded by
repository-lock-derived offline locked runs; only final results retained.

Commands (after unpacking this directory at /tmp/t2426-form):

```sh
# Working directory /workspace for head, /opt/tasks/T-2419 for baseline:
cargo run --offline --locked --quiet --manifest-path /tmp/t2426-form/head/Cargo.toml
cargo run --offline --locked --quiet --manifest-path /tmp/t2426-form/baseline/Cargo.toml
c++ -std=c++17 -Wall -Wextra -Werror /tmp/t2426-form/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2426-form/native
/tmp/t2426-form/native
```

## Actual observations and assertion separately

Both Rust revisions produce identical results:
connection and headers Continue; body Deny status403 associated with rule949110;
logging Continue. URLENCODED parsing succeeds, error=false, field test=value.
Legacy messages: 920180 phase1, 922110 phase2, 949110 phase2, all transaction1.
Native-compatible retained channel: [920180,922110].

Native: load succeeds (854); connection/URI/headers/append/body/logging return1;
no header/body intervention; same field test=value. Both callback and retained
message channel contain only 920180 phase1 associated with ordinary-form.
Transaction1 and ordinary-form are mapped one-to-one, not compared as literal IDs.
No timestamps/random strings normalized away from semantic evidence.

Original assertion (absence of 920420) passes on each implementation separately.
It does NOT prove compatibility: actual body result and message associations differ.
The common phase1 notice follows the explicitly absent Content-Length header;
no adapter-added framing was invented to suppress it.

## Diagnosis and limits

Form parsing is successful, not a representation failure. Source hypothesis:
evaluate.rs RuleCondition::TxRegex applies the has_candidate guard to negated
String predicates but not general regex predicates when selection is empty.
The additional phase2 message is consistent with that general empty-selection
behavior; the later denial is consequential. No selected TX state was directly
measured, so this is a source-supported hypothesis, not an instrumented proof.
The relevant evaluate.rs implementation is byte-identical across these endpoints.
Owner must establish the general fix with inert fruit-label component controls.

This does not reproduce FTW's HTTP transport or any implicit headers it might add;
it represents the unchanged source-defined transaction via public engine APIs.
It is not whole-suite, full-harness, all-log-channel, coverage, Clippy, formatting,
clean-build, or §6.4 independent safety evidence. Raw Rust messages and retained
messages are distinguished. No project-authored Rust unsafe/FFI was added by this
scratch work; native C++ invokes existing public APIs. Actual product-fix unsafe
impact inventory belongs to the implementation PR, not this measurement.

## 中文摘要

本记录是参与作者的本地公开 API 对照，不是独立复验。仅使用已确认无钩子的
原始普通 POST 表单，未修改规则、测试或产品代码，也未运行其他 CRS 用例。
固定配置为 2165 字节；选定测试及配置引用文件与 af4996c 本地源码包一致。
历史版本和任务版本的 Rust 实测相同：表单字段均正确解析为 test=value，
但请求体阶段返回 403，且额外产生第二阶段消息；原版 v3.0.17 继续处理。
原始“不得出现 920420”断言两端均通过，此结果不能代替实际行为对照。
源码疑点是模式选取的 TX 集合为空时，否定正则条件仍被视为匹配，后续拒绝
是其结果；尚未直接测量被选取的 TX 状态，不宣称已完成根因证明。
本记录未模拟 FTW 传输隐式添加的头，不代表完整测试框架或整套兼容性证据。
