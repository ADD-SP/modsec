# logdata 中的当前规则修订号宏

匹配规则的保留 `logdata` 使用 `%{RULE:rev}`、`%{RULE.rev}` 或 `%{rule.rev}` 时，宏会读取该规则自身的修订号元数据。修订号按原文本保留（包括前导零）；未声明 `rev` 的规则展开为空值。该展开仅属于当前规则，不会递归解释看起来像宏的修订号文本。其他大小写形式不是别名。永久复现和范围说明见 `verification/gaps/T908-current-rule-revision-logdata.md`。
