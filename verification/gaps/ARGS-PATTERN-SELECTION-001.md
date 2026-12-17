# ARGS-PATTERN-SELECTION-001

Category: semantic difference / missing selection. Status: open, outside T-2609's literal fix.
Discovery SHA: ef0004b1564320407327178b85692397eb3a2b65.

`ARGS:/^fruit$/ @contains pea`, `/fruit?fruit=pear&fruit=peach`: native selects both, trace `|pear|peach`, singular `ARGS:fruit=peach`; Rust selects nothing. Six positive pattern controls reproduce this; four empty/miss controls agree. Complete inputs, raw outputs, provenance and commands: [paired matrix](ARGS-LITERAL-REPLAY-001/README.md). The fix leaves every pattern output unchanged. No permanent assertion codifies this defect as intended behavior. Independent confirmation and generalized implementation remain outstanding.

中文：组合参数模式未选出官方选出的值。六个正例存在差异，四个空值/未命中对照一致；本次字面键修复未改变这些结果。完整输入、原始输出、命令及版本见链接；仍待独立确认和修复。
