# Unicode 映射文件

`SecUnicodeMapFile` 在编译基于文件的规则集时加载不可变映射：

```apache
SecUnicodeMapFile unicode.mapping 20127
```

第一个参数是本地映射文件，第二个参数是十进制代码页。相对路径以包含
该指令的配置文件所在目录为基准（包括被包含的配置文件）；绝对路径保持
原样。文件缺失、条目格式错误或文件中没有所选代码页时，加载失败。映射
属于对应规则集，因此并行使用的独立规则集可以安全地采用不同映射。映射
用于 `t:urlDecodeUni`，包括 `multiMatch` 各轮。未显式提供映射时，`%uHHHH`
按 ModSecurity 默认字节语义转换为低字节；U+FF01..U+FF5E 则映射为 ASCII `!`..`~`。
若显式映射包含该标量，则优先使用显式映射。缺失条目采用同样的低字节/全角
回退转换，不会保留 `%uHHHH` 文本。例如，使用 `1252\n1242:51 ff34:5a\n`
映射时，`%u1242+%uFF34+%u2363` 转换为 `Q Z c`；未配置映射时则为 `B T c`。
实测范围和局限见[普通回退转换证据](../verification/gaps/TRANSFORM-MAP-FALLBACK-001.md)。

`RuleSet::unicode_map_code_page()` 在选择映射时返回 `Some(page)`，未配置指令时返回
`None`。它仅报告已存储元数据中的有效十进制代码页，不会公开路径或映射表。例如，
包含 `20127` 节和 `0041:41` 条目的无害映射会选择 ASCII 代码页 20127。
