# Empty rule metadata compatibility

The v3.0.17 reference rejects an explicitly empty `@streq` parameter and an explicitly empty `logdata:''` value during rule loading. Non-empty values and omitted `logdata` remain valid. The Rust loader preserves these distinctions and reports a load error rather than accepting these forms.

See [RULE-EMPTY-LOGDATA-001](../verification/gaps/RULE-EMPTY-LOGDATA-001.md) for synthetic native measurements and limits.
