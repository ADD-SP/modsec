# JSON argument count limit

With an explicit `SecArgumentsLimit`, JSON body labels share the configured argument allowance with query arguments. Query labels are retained first; JSON labels are retained in parser order up to the remaining capacity. When further JSON labels exceed that capacity, request-body processing completes normally with the permitted prefix available to phase-two rules and `request_body_error()` set. The request body remains the complete host-provided byte slice. An absent directive retains the existing default behavior. After body processing, `REQBODY_PROCESSOR_ERROR` is independently readable as `0` for successful JSON processing and `1` when this JSON argument limit is exceeded; it does not replace `REQBODY_ERROR`. This engine behavior is covered by phase-two rule marker regression tests.

## JSON 参数数量限制

显式配置 `SecArgumentsLimit` 时，请求体 JSON 标签与查询参数共同使用该数量上限。查询参数优先保留；JSON 标签按解析顺序保留至剩余容量。超出容量时，请求体处理仍正常完成，允许的前缀供第二阶段规则读取，并设置 `request_body_error()`。宿主提供的请求体字节保持完整。未配置该指令时，原有默认行为不变。请求体处理后，`REQBODY_PROCESSOR_ERROR` 可独立读取：JSON 处理成功时为 `0`，超出此 JSON 参数上限时为 `1`；它不取代 `REQBODY_ERROR`。引擎行为由第二阶段规则标记回归测试覆盖。
