# 源文件读取回执

`Engine::load_file_with_receipt` 可选返回不可变 `SourceRead` 回执，按深度优先声明顺序记录每次成功读取。每项包含请求路径、规范化解析路径、由外至内的规范化 Include 祖先路径及实际读取的 UTF-8 字节。重复 Include 保留为独立记录；空文件字节为空。仅在完整规则集成功加载时返回回执；错误仍会报错，不返回部分规则集或回执。默认加载不保留额外字节副本。回执记录本次加载实际读取内容，之后修改文件不会改变回执。这仅报告源文件读取，不包括外部资源清单、失败加载轨迹或执行/覆盖率。

规则使用已注册扩展时，可调用 `load_file_with_config_and_receipt(path, &config)`；配置化源加载对应 API 为 `load_sources_with_config_and_phrase_receipts(units, &config)`。

```rust
let (rules, reads) = modsec::Engine::new().load_file_with_receipt("rules.conf")?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

对于显式内存根并包含本地文件的场景，使用 `load_with_source_and_includes_with_receipt`；其配置版本接受 `EngineConfig`。内存根绝不会被打开或列入回执；祖先链从实际包含它的磁盘文件开始。普通内存根加载仍不捕获回执。

内存根加载失败时，只要源映射能够确定位置，带回执和普通加载器会返回相同的强类型错误及物理源路径/行号。这只是失败加载的诊断上下文，并非部分回执：失败时不会返回回执。对于来源有歧义或不可用的解析错误，可能无法提供物理范围。永久反例及已验证的 API 边界见 `verification/gaps/T1592-receipt-origin.md`。
