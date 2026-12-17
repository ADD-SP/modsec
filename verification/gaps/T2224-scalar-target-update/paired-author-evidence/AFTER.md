# T-2273 paired author evidence: combined BEFORE / AFTER

Participating Designer measurements by agent-5378; NOT independent verification.
BEFORE Rust task fork: `3d5f6235fc27a3581554381b17b7be4092e966eb`.
AFTER exact requested production checkpoint: `e98d410e0a13078040bb23dd505b52bfee15a793`.
Both are actual detached disposable source checkouts, not inferred GitHub base.
No product source edits or commits. Public client sources are preserved here.

## Results

All seven rule configurations accepted by both engines. Same 16 fresh ordered
transactions per configuration: 112 measured ordered-message projections.
BEFORE: 93 agree / 19 differ. AFTER: 112 agree / 0 differ.
Separate observation assertions: BEFORE 43/43 and AFTER 43/43. BEFORE assertions
explicitly assert known differences; they are NOT compatibility pass counts.

Exact public minimal: ordered IDs [426611,426612]; later hits Rust BEFORE1,
native2, Rust AFTER2. Ordinary original+query+form: hits BEFORE1/native3/AFTER3.
Duplicate query/form in both arrival orders: BEFORE1/native2/AFTER2.
Changed fruit/key/message/tag labels likewise AFTER agrees with native.
Single retained message, singular/plural metadata, version/revision, ordered
tags and later phase2/phase4 TX readbacks agree AFTER. No-update, absent-message,
misses, added-only, original-only, wrong-source and fresh-negative controls agree.
All recorded phase calls succeed: Rust Continue and native integer1, not falsely
compared as equivalent representations. No intervention calls.

## Input continuity and reproducibility limitation

The runtime restart discarded the prior /tmp files. Original inode continuity
across turns is unavailable and is NOT claimed. Restored exact archived bytes
from immutable BEFORE artifact a1677301-2bc7-45aa-a718-3df63f81bdb1
(SHA256 1509737033d9e5416350d5751e754cd395b1abdf31a3d162618b7d1058658ec1).
All nine frozen rule/manifest/input hashes verify; generator was NOT rerun.
Within this AFTER run both clients use the SAME restored physical input files.
physical-inputs-before.txt is historical, physical-inputs-after.txt is current.
Native was recompiled from source and rerun on those same restored physical
files: native-after.raw is byte-identical to original native.raw (public ordered
observations only). Thus original normalization remains valid. Native stderr
contains engine-generated IDs; it is separate, not normalized away as agreement.
No archived executable was used. Native runtime reports ModSecurity v3.0.17;
installed pkg-config version is 3.0.17; official tar hash matches Appendix A.
Cargo.lock is byte-identical BEFORE/AFTER.

## Commands and scoped checks

Use README.md commands, with the exact AFTER SHA above in a fresh product clone,
and replace rust-before.raw/build.log with rust-after.raw/build.log. Build native
from native.cpp; save its output as native-after.raw and compare to native.raw.
Run `python3 compare.py after` and `python3 check_observations.py after`.
Do not regenerate files. `sha256sum -c inputs.sha256` checks files in the original
/tmp/t2273-pair location (or adapt only its path prefix when extracting elsewhere).
Recorded AFTER commands succeeded separately:
- disposable git checkout and exact HEAD verification;
- g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity), exit0;
- native public client execution, exit0; cmp original/new native raw, exit0;
- cargo run --locked -p modsec --example t2273_pair, dev profile, exit0;
- compare.py after, exit0: 0 differences; check_observations.py after, exit0:43/43;
- frozen input hashes before and after execution, exit0; lockfile cmp, exit0;
- git diff --exit-code in disposable product and primary clean status, no edits.
No separate product build, regression tests, Clippy, fmt, Safety or independent
acceptance run is claimed. Those remain the author's/independent roles' checks.
versions-after.txt allowlists only revision/tool versions/build flags/reference
tar hash/OS architecture; no process environment or credentials collected.

Scope is finite ordinary fruit pass/log rules and recorded public fields only.
Not a proof of full equivalence: no regex/capture, multiMatch, unsupported forms,
chains, concurrency, persistent state, audit sinks, arbitrary byte metadata,
official suites, random tests, security research, traffic or instrumentation.
README.md retains full BEFORE method and exact public example provenance.

## 中文摘要

本证据为参与设计者的作者测量，非独立验证。实际任务分叉版本对照中，112项
有19项差异；上述精确修复版本中，112项已测有序消息投影全部一致，另有43/43项
观测断言通过。公开最小示例累计值由1变为官方实测的2，三来源例由1变为3。
跨轮运行环境清理导致旧物理文件丢失；已从不可变存档恢复完全相同字节并校验，
本轮两端共用同一组物理文件，重新编译运行的官方客户端输出与原始记录逐字一致。
不声称跨轮inode连续性，也不声称完整兼容或独立验收；范围与限制如上。
