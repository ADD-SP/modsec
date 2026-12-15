# RULE-EMPTY-LOGDATA-001 — empty RULE logdata load acceptance

- Category: load compatibility gap
- Status: fixed in Rust loader; empty operator text and empty quoted `logdata` each independently rejected by native parser
- Scope: rule 55124 from shared PR #559 four-rule fixture; ordinary simple SecRule load
- Found on: workspace base `63015f163c09b4beb0e4aa7539d01e423f0de2d4`; reference PR #559 head `d8727d20cb74d8a4685bd64075019d5b18d905ba`
- Exact shared fixture and SHA-256: public comment 7743964107, intact artifact `20446bbd-e780-47c9-977c-f1fd7afbb6ae`, SHA-256 `27a5025a3b146316345379463fc3e4acbd8d58097d827734dda82d31074b4ff3`. Rule 55124: `SecRule RULE:logdata "@streq " "id:55124,phase:1,pass,log,msg:'empty-logdata-member',logdata:''"`.
- Reference environment: installed libmodsecurity `pkg-config --modversion modsecurity` = `3.0.17`; native harness calls `RulesSet::loadFromUri` and prints return and `getParserError()`. Build: `g++ -std=c++17 /tmp/probe.cpp -o /tmp/probe $(pkg-config --cflags --libs modsecurity)`; run `/tmp/probe <fixture-path>`. No upstream source modifications.
- Results, single-rule files with SecRuleEngine On and rule ID 55124: empty operator + empty logdata => load -1, syntax error unexpected Id; empty operator + nonempty `logdata:'pear'` => -1, unexpected Id; nonempty `@streq pear` + empty `logdata:''` => -1, unexpected end of file; nonempty operator + nonempty logdata => load 1; nonempty operator with omitted logdata => load 1; ordinary nonempty `fruit=quince` logdata => load 1. Original four-rule fixture => load -1, line 5, column 40, unexpected Id.
- Interpretation: each dimension independently causes rejection; combination is not the sole cause. Do not claim transaction parity from rejected fixture.
- Rust observation: public independent comparison #559 comment 7743964107 reports exact shared fixture loaded in Rust and messages 55121, 55122, 55124 observed. Current workspace contains the corresponding selector path. Narrow acceptance rather than widen logdata.
- Boundary: synthetic local rules only. No claim about other action kinds/parser productions. No network traffic.
- Regression: `crates/modsec/tests/empty_operator_metadata.rs` independently checks empty operator with nonempty data, nonempty operator with empty data, combined empties, and accepted nonempty/omitted controls. Exact selector `RULE:logdata` retained. No ID-specific production branch. Rust checks recorded in PR.
