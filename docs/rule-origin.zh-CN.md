# 规则声明来源

`RuleSet::rule_origin(id)` 返回成功编译的、显式编号的普通 `SecRule` 声明所在的规范化文件路径和从 1 开始的物理行号。该查询只读，已编译规则集保持不可变并满足 `Send + Sync`。

```rust
use modsec::Engine;

let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7,phase:1,pass\"")?;
assert_eq!(rules.rule_origin(7), None); // 内存输入没有文件系统来源。
# Ok::<(), Box<dyn std::error::Error>>(())
```

从文件加载的规则保留其真实声明来源，包括被包含的文件。未知 ID 和没有文件来源的规则返回 `None`；此 API 不会通过扫描规则文本推测位置。


宿主提供规则文本、但希望相对本地资源以指定来源为基准时，可调用
`Engine::load_with_source(text, path)`。该路径仅用于来源信息：不会读取该路径下的规则，
不会展开 `Include`，也不会改变当前工作目录或通配符行为。此入口的加载错误使用
`SourceError::RuleAt`，包含指定路径及带类型的 `LoadError` 行号。`Engine::load(text)`
仍不带来源。需要保留自定义注册表时使用 `load_with_source_and_config`。

若调用方提供的根文本包含普通本地 Include，可显式选择
`Engine::load_with_source_and_includes(text, path)`（或其 `_and_config` 变体）。
`path` 仅作为来源标识和相对路径基准；根文本不会写入文件。被包含文件由常规文件
加载器相对于其所属来源读取。该方法不会改变无来源的 `Engine::load`。

多个具有独立基准路径的内存根可使用 `Engine::load_with_sources_and_includes(&[(text, path), ...])`；根及展开后的子文件按顺序编译为一个规则流。根路径仅作元数据和相对路径基准，不会读取根文件。`_and_config` 变体接受常规 `EngineConfig`。现有 `load_sources` 仍是不展开 Include 的 API。

切片可以为空或仅含一个根。多个根中的普通相对 Include 分别以各自路径为基准，即使不同根包含同名相对文件也彼此独立。根和子文件按输入顺序进入同一个编译器流；声明和配置遵循普通合并流语义，并非多次原生加载。规则来源及带类型错误指向实际根或被包含子文件。缺失子文件仍为 `SourceError::Io`，无效子规则仍为 `SourceError::RuleAt`。
