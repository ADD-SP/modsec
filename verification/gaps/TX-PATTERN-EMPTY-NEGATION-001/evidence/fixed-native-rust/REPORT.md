# Participating author rerun / 参与作者复测

Exact fixed revision: 9c4c48d93c2659905a44ab921fe8b67dfc7331bc (local git object exported unchanged with git archive into /tmp/t2426-fixed-src).
Original: exclusively CRS af4996c059bb1bdfc269f685b5c816d33027f242 REQUEST-920-PROTOCOL-ENFORCEMENT/920420.yaml ordinal0/test_id1/stage0. Selected bytes match previously screened inert ordinary POST form (test=value), with no hooks/actions. File matches local archive; SHA256 ffdf38c1eb011a1f0b848341ca3af862bb0c87892c9eed58a5578e833ef58ac7. No other original executed or examined.
Profile: unchanged 2165 bytes, SHA256 0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165. Native v3.0.17 public API, fresh source-built C++ client. Rust unchanged public APIs, repository-derived lock, offline locked build, inherited Cargo settings. No network, instrumentation, product edits or commits.

Commands:
- git archive 9c4c48d93c2659905a44ab921fe8b67dfc7331bc | tar -x -C /tmp/t2426-fixed-src
- cargo run --offline --locked --quiet --manifest-path /tmp/t2426-fixed-client/Cargo.toml
- c++ -std=c++17 -Wall -Wextra -Werror /tmp/form-evidence/t2426-form/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2426-native
- /tmp/t2426-native

Both commands exit 0. Rust connection/header/body/logging return Ok(Continue); URLENCODED error=false and field test=value. Native load=854; connection/URI/header/append/body/logging return1, no header/body intervention, same field. Final Rust legacy and retained messages contain only 920180 phase1, transaction1. Native callback and retained channel contain only 920180 phase1, ordinary-form. Transaction identity mapping is one-to-one. Original absence-of-920420 criterion passes on both separately. Thus the previously observed phase2 discrepancy is absent on this fixed revision, within these measured channels. No claim about full harness, whole suite or all log channels; this is participating author QA, not independent verification or Safety evidence. Product fix inventory/review remains owner's responsibility.

中文：仅复测已确认无钩子的原始普通表单。固定修订下双方表单解析一致，请求体阶段均继续处理，仅保留同一第一阶段消息。原始断言两端均通过；此前第二阶段差异在本次范围内不再出现。不代表整套测试框架、独立验证或 unsafe 专项证据。
