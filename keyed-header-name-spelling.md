# Keyed header-name spelling

## Scope and design

For keyed `REQUEST_HEADERS_NAMES` and `RESPONSE_HEADERS_NAMES` direct selectors, matching remains ASCII-case-insensitive, but retained match identity now uses the selected candidate's original header name. The implementation uses the existing selected candidate provenance (target position, candidate bytes, and original name); it does not alter caller storage, matching order, or unkeyed iteration. It is confined to direct match-name projection. The prior `REQUEST_HEADERS`/`RESPONSE_HEADERS` keyed-value behavior, transformation behavior, scalar priority and action order are unchanged. Later TX candidate replay (including first-vs-last duplicate differences from native) and unkeyed ordering are explicitly outside this change.

## Evidence and reproduction

`verification/evidence/T1465/` contains unchanged C++17 and Rust source clients, original and reduced physical rule fixtures, shared synthetic inputs, raw observations, analysis, exact commands and environment. Reproduce with `bash verification/evidence/T1465/reproduce.sh /workspace` in the specified isolated reference environment. It rebuilds source clients against local unmodified v3.0.17 and Rust revisions; do not execute archived binaries. The measurement established that native direct name-family match data retained `REQUEST_HEADERS_NAMES:X-Fruit-Stand` and `RESPONSE_HEADERS_NAMES:X-Fruit-Stand`, while the pre-fix Rust result retained lower-case lookup spelling. Unique candidates isolate this result; duplicate/reversed, absence, transformed-lowercase and fresh transactions are also represented. Existing T1465 report records its exact revisions and finite scope. Its prior-vs-head TX replay discrepancy is not attributed to this change.

Permanent regression: `keyed_header_name_targets_keep_original_candidate_spelling` exercises both name families using a lowercase keyed selector and original-case retained names through `MATCHED_VAR_NAME`; it tests normal request-header and response-header phases.

## 中文

### 范围与设计

`REQUEST_HEADERS_NAMES` 和 `RESPONSE_HEADERS_NAMES` 的 keyed 直接选择器仍按 ASCII 大小写不敏感方式匹配，但保留的匹配身份现在使用被选候选项中的原始头名称。实现复用现有候选来源信息（目标位置、候选字节及原始名称），不修改调用方存储、匹配顺序或无键迭代。变更仅限直接匹配名称投影；既有 `REQUEST_HEADERS`/`RESPONSE_HEADERS` keyed 值行为、转换、标量优先级和动作顺序均保持不变。后续 TX 候选重放（包括与原版不同的重复项首/末候选结果）及无键顺序不属于本变更。

### 证据与复现

`verification/evidence/T1465/` 保存未修改的 C++17 与 Rust 客户端源码、原始及缩减物理规则夹具、共享合成输入、原始观测、分析、精确命令和环境。须在指定隔离参考环境运行 `bash verification/evidence/T1465/reproduce.sh /workspace` 复现；该脚本从源码构建客户端，对接本地未修改的 v3.0.17 与 Rust 版本，不运行存档二进制。实测表明原版直接名称族匹配数据保留 `REQUEST_HEADERS_NAMES:X-Fruit-Stand` 和 `RESPONSE_HEADERS_NAMES:X-Fruit-Stand`，修复前 Rust 保留小写查询键。唯一候选隔离了该现象；证据也涵盖重复/反向顺序、缺失、转换为小写和新事务。既有 T1465 报告记录准确版本与有限范围；其中 TX 重放差异不归因于本次变更。

永久回归测试 `keyed_header_name_targets_keep_original_candidate_spelling` 使用小写 keyed 选择器及 `MATCHED_VAR_NAME` 检验两类名称族原始大小写，并覆盖请求头与响应头阶段。
