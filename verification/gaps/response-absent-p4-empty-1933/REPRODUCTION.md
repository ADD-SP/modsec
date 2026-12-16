# RESPONSE-ABSENT-P4-EMPTY-1933

## Scope / 范围

**English.** A selected `text/plain` response with no response-body attachment is absent in the public transaction API, yet phase-four `RESPONSE_BODY` evaluation observes the empty value on the native baseline. This repair uses a temporary empty phase-four evaluator view only after response-body access and MIME selection checks succeed. It leaves the transaction's caller-visible `response_body()` and retained-body readback absent, does not create a submission or `ResponseBodySubmitted` observer event, and does not alter phase five or selected/unselected filtering. Explicitly submitted empty remains present. The case is ordinary local synthetic fruit-label pass/log behavior only; no claim beyond the inputs and public observations reproduced here.

**中文。** 对已选中的 `text/plain` 响应，即使宿主未附加响应体，公开事务 API 中仍表示为缺失；但原生基准在第四阶段将 `RESPONSE_BODY` 作为空值求值。本修复仅在响应体访问和 MIME 选择检查成功后，为第四阶段求值临时提供空值视图。调用方可见的 `response_body()` 与保留体读取仍为缺失，不创建提交或 `ResponseBodySubmitted` 观察事件，也不改变第五阶段或 MIME 筛选行为。显式提交的空体仍表示为存在。此处仅覆盖本地合成水果标签 pass/log 示例，不对已复现输入和公开观察之外作兼容性声明。

## Provenance / 来源

The exact original public evidence is preserved in `public-appendix-7780704149.md`, copied verbatim from full public PR #954 discussion item #7780704149; its paired original report is discussion item #7780589711. The appendix reproduces the original final source, shared fixture bytes, raw observations, commands and measured scope. The executable source and fixture files alongside this record were extracted verbatim from that appendix. Fixture hashes:

- `absent-minimal.conf`: `ed20ad8193979cbb54390a0b923a2a97cadd508c88f3f3c2b70cabfad3b5cf90`
- `absent-minimal.tsv`: `0338b196069fec99ee747419ab20fcbccf43f844d40b6c951a79a4f8292a0eec`

Original reported product endpoint: `5e558a7d945d27c9f7a3fa7a9b7d6d648f826d18`. The public report explicitly did not attribute the mismatch to PR #954. Current-run “before” captures were also reproduced at the assigned checkout's initial `a54e417a8bd6d59fd3646cfc8f3c2df4668e626f`; do not treat this as execution of the earlier endpoint.

## Reproduction / 复现

Run from repository root. Installed reference is unmodified public ModSecurity `3.0.17` (`pkg-config --modversion modsecurity`). Both programs read the exact same physical `.conf` and `.tsv` files; the only two transactions are synthetic `absent` and explicitly empty controls. The C++ reference is compiled from the preserved source, not an archived binary:

```sh
D=verification/gaps/response-absent-p4-empty-1933
pkg-config --modversion modsecurity
rustc --version
cargo --version
cp "$D/rust.rs" crates/modsec/examples/probe_absent1933.rs
g++ -std=c++17 -Wall -Wextra "$D/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/probe1933-native
/tmp/probe1933-native "$PWD/$D/absent-minimal.conf" "$PWD/$D/absent-minimal.tsv" > "$D/native-after.out" 2> "$D/native-after.err"
cargo run --locked -p modsec --example probe_absent1933 -- "$PWD/$D/absent-minimal.conf" "$PWD/$D/absent-minimal.tsv" observe > "$D/rust-after.out" 2> "$D/rust-after-build.log"
```

Before-fix outputs from the same physical source/fixtures and invocation are `native-before.out`, `native-before.err`, `rust-before.out`, `rust-before-build.log`. After-fix outputs are the corresponding `*-after*` files. Versions observed: ModSecurity `3.0.17`; rustc `1.100.1 (20ddd0171 2026-11-25)`; cargo `1.100.1 (3acc79c0c 2026-11-05)`; C++ compiler `g++ Debian 14.2.0-19`.

## Observations / 观察

Before fix: for `absent`, native logs ordered messages `981206 empty4`, `981207 b=` while Rust logs only `981207 b=`. For `empty`, both log both messages. After fix, both clients log those same two ordered messages for both cases. Rust's absent readbacks remain `original=None retained=None`; its explicit-empty readbacks remain present-empty. No response-body-submitted host event is emitted for the absent case; the explicit empty case retains its existing submission event. Native phase return `1` and Rust `Ok(Continue)` are recorded but are not interpreted alone as proof of matching; ordered public rule messages establish the contrast.

The permanent integration test `selected_absent_response_body_matches_phase_four_empty_but_stays_absent` also checks selected status 200/204, explicit empty, missing and unselected MIME, access disabled, and the absent attachment's observer calls/event absence. Existing adjacent submission tests remain in the same integration binary. This artifact does not claim coverage of audit sinks, invalid/binary bodies, allocation failures, repeated phase calls, performance, random inputs, or unsafe verification.

## Gap record / 差异记录

- ID: `RESPONSE-ABSENT-P4-EMPTY-1933`; category: semantic difference; status: fix implemented, awaiting independent review and independent integrated-main verification.
- First reported on product endpoint `5e558a7d945d27c9f7a3fa7a9b7d6d648f826d18`, in public discussion #7780589711 and exact preservation appendix #7780704149 on merged PR #954 (`e208951ab09a026004d39bb731f025ec764ab1c7`). No origin attribution to #954.
- Root cause: phase four passed the still-absent public `Request` to variable resolution. `RESPONSE_BODY` has no target values when absent, although native selected-body phase-four matching sees the empty value.
- Fix: selected phase four gets a private synthetic empty rule-facing view; separate internal metadata ensures `RESPONSE_CONTENT_LENGTH` remains absent, while transaction readback and host observations remain unchanged.
- Permanent regression: `crates/modsec/tests/response_body_submission.rs::selected_absent_response_body_matches_phase_four_empty_but_stays_absent`; applicable adjacent regression `crates/modsec/tests/response_content_length.rs::empty_body_has_zero_and_omitted_body_does_not_match`.
- §6.4 impact: no unsafe blocks/functions/impls, FFI, or project-authored unsafe objects were added or changed; no direct or indirect unsafe object is affected.
