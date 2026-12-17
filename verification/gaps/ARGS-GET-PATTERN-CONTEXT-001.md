# ARGS-GET-PATTERN-CONTEXT-001

Category: semantic difference. Status: open, outside T-2609 and T-2608 bare-identity fixes.
Discovery SHA: ef0004b1564320407327178b85692397eb3a2b65.

`ARGS_GET:/^fruit$/ @contains pea`, `/fruit?fruit=pear&fruit=peach`: TX trace `|pear|peach` and adjacent effects agree. Native singular context `ARGS_GET:fruit=peach`; Rust `ARGS_GET:/^fruit$/=pear`. Six positive controls show identity/context differences, four empty/miss controls agree. Complete inputs, outputs and commands: [paired matrix](ARGS-LITERAL-REPLAY-001/README.md). T-2609 preserves pattern outputs unchanged. Permanent regression asserts only the aligned forward TX effect, not the incorrect singular identity. Independent confirmation and implementation remain outstanding.

中文：仅查询参数模式的 TX 副作用一致，单值名称/值不同。六个正例存在差异，四个空值/未命中对照一致。本次修复保留模式行为，回归仅断言已一致的 TX 顺序，不固化错误名称。版本、完整输入、原始结果及复现命令见链接，仍待独立确认及修复。
