# 短语资源编译回执

`Engine::load_sources_with_phrase_receipts` 是普通源文件加载的可选版本，返回 `(RuleSet, Vec<PhraseResourceReceipt>)`。每次成功读取 `@pmFromFile`/`@pmf` 文件都会按编译顺序产生一条回执。回执提供解析后的路径及编译实际使用的原始字节；重复引用会产生多条回执。加载失败仍返回原有 `SourceError`，普通加载 API 不保留或返回回执数据。

相对资源路径依据对应规则源文件路径解析。回执是成功读取时的快照，不保证文件之后仍包含相同字节。

若规则依赖已注册扩展，可使用 `load_sources_with_config_and_phrase_receipts(units, &config)`；它在配置化编译时提供相同的短语资源回执。
