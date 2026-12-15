# `SecWebAppId` quoted labels

The Rust `RuleSet::web_app_id()` getter preserves the behavior observed in ModSecurity 3.0.17: a double-quoted label separated from `SecWebAppId` by exactly one ASCII space includes its closing quote in the readback; two or more ASCII spaces omit that quote. For example, `SecWebAppId "Apple"` reads back `Apple"`, while `SecWebAppId  "Apple"` reads back `Apple`. Unquoted labels are unaffected. This spacing-sensitive behavior is intentional compatibility behavior, not a recommendation for configuration style.

## 中文

Rust `RuleSet::web_app_id()` getter 保留了在 ModSecurity 3.0.17 中观察到的行为：`SecWebAppId` 与双引号标签之间恰好有一个 ASCII 空格时，读取值包含结束引号；有两个或更多 ASCII 空格时，读取值不包含结束引号。例如，`SecWebAppId "Apple"` 读取为 `Apple"`，而 `SecWebAppId  "Apple"` 读取为 `Apple`。无引号标签不受影响。这种空格敏感行为是有意保留的兼容行为，并不代表推荐的配置风格。
