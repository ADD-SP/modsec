# DEFAULT-TX-IMPLICIT-ONE-001

- Category: missing syntax/semantic capability.
- Status: **open**, not repaired by T-2915.
- Found on public main `e004aee19701ef9de863d23c588474fc4e8ffa43` compiler during T-2915's author characterization; unchanged after its ordering repair.
- Input: `CONDITIONAL-DEFAULT-TX-ORDER-001/invalid.conf` (filename retained, not a claim of native invalidity).
- Actual native pristine v3.0.17: accepts, matching POST intervention 425, TX.fruit=`1`; fresh GET no intervention/value.
- Actual Rust: rejects at default declaration, LoadErrorKind::Syntax, invalid default setvar. Existing rejection regression remains; no claim of compatibility for it.
- Commands, clients, environment and full paired results: `CONDITIONAL-DEFAULT-TX-ORDER-001/README.md`, `after.txt`, section `invalid.conf`.
- Investigation: default assignment admission requires `=`; native accepts the no-equals spelling as an implicit value of one. Separate from runtime assignment ordering. No independent verification/closure yet.

中文：开放的缺失能力；T-2915 不修复。本目录关联的 invalid.conf 虽然命名为 invalid，原生 v3.0.17 实际接受无等号的默认 setvar，匹配 POST 得到 TX.fruit=1 并干预 425；Rust 以语法错误拒绝。新鲜 GET 原生无值或干预。输入、两端原始输出及命令见上述目录。原有拒绝断言保留，不据此声称兼容。等待独立复验与后续修复。
