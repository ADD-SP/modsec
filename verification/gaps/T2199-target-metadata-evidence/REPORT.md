# Participating Designer author evidence — T-2199 BEFORE

## Provenance and method
This is author-team evidence, not independent verification or review.
Task `get_task.workspace.base` and measured clean source checkout HEAD both:
`7f4af0d951bcc483472c7a8b067d15ef70ee73d9`.
Physical checkout `/tmp/T2199-pairs/before`; physical shared inputs `/tmp/T2199-pairs/evidence/fixtures`.
The primary product checkout was untouched. All clients were compiled from source locally.
Native installed public interfaces: `processURI(uri, "GET", "HTTP/1.1")`,
`processRequestHeaders`, `processRequestBody`, and ordered `tx.m_rulesMessages`.
Rust public interfaces: `Engine.load`, `Request::with_uri`, request header/body phase methods,
and ordered `tx.messages()`; no custom observer, instrumentation or intervention calls.
No request headers or body bytes are attached. Each config loads once and is reused
for seven new transactions in file order, including fresh-empty after hits/misses.

18 finite ordinary synthetic fruit pass/log configs × seven transactions = 126
paired observations. No official corpus, security tests, network traffic or policy execution.
Exact-{Id,Tag,Msg} preserve the checked-in test's complete rule/update text and respective
IDs 32020, 32021, 32022. The original source filename/line context is not an asserted
observable here. Altered inputs use basket/addon/quince and orchard labels, not merely IDs.
No-update, mismatched message/tag, original-only, added-only, both, neither, missing-name,
fresh-empty controls distinguish applied additions from original selectors.
Separate `*-later` configs expose assignment through an ordinary subsequent TX rule;
the exact regression configs have no appended observer rule.

Public PR #938 discussion was read through all 124 entries (next_offset null).
Full public comment 7797428614 is retained verbatim as scope context. Per explicit task
instruction, its unrelated mixed-header/RESOURCE/scalar residuals are not re-created.
This work measures the exact checked-in regression, not a reconstructed unrelated gap.
The checked-in test itself is owned/run by the author, not duplicated as a claimed
Designer test result. No historical 436330/2575d9 revisions were replayed.
The repository's native_query_phase.cpp was read solely to confirm API signature:
its original example (which includes an intervention) was NOT executed or cited as evidence.

## Actual BEFORE results
All 18 configurations load on both engines. All 126 native URI/header/body calls
return 1; all Rust header/body results are Ok(Continue). These are API-specific raw
values, not numerically equated. 122/126 declared message/phase projections agree.
Four differ: exact-Id/both, altered-Id/both, and the corresponding separate Id-later/both.

For exact-Id/both, native message 32020 data is `ARGS:added=apple`, while Rust's
is `ARGS_GET:original=apple`. Exact Tag/Msg both already choose `ARGS:added=apple`
on the baseline. Altered Id native chooses `ARGS:addon=quince`, Rust chooses
`ARGS_GET:basket=quince`. Later Id observer logs the same respective name,
confirming a host-visible assignment consequence rather than a message-only difference.
Original-only and added-only agree for all selectors; fresh-empty emits no message.
None/MsgMiss/TagMiss do not activate the added selector. All declared tags/message text,
IDs, counts and retained order agree except those reported logdata/assignment differences.
This supports a bounded ById regression finding; it does not infer introduction commit.

## Raw data, normalization and assertion boundary
`results/*.raw` retains complete bounded client stdout and `.stderr` separately;
`before-comparison.json` retains ordered normalized records per config/transaction
and enumerates differing transactions. Comparison does not rewrite rule text/data,
IDs, message order or input. Native positive load count and URI/header/body return 1
map to accepted/completed; Rust LOAD OK and Ok(Continue) map likewise. Messages are
projected as [rule_id, message, logdata, tags]. No random IDs/timestamps/addresses are
collected; no nondeterministic normalization is necessary. The assertion is equality
of this explicit projection, NOT full compatibility or an assertion of every log field.
Rust TX readback is not used; assignment is exposed identically by later rule messages.
No audit sink, source-origin, plural metadata, body/post, response, chain/pattern/count,
capture, random volume, unsafe/safety assessment, or independent acceptance claim.

## Reproduction, versions, checks (separate)
Run `bash REPRODUCE.sh /path/to/local/modsec/repo [exact-after-sha]`.
It clones clean source locally, verifies exact endpoint, builds locked/offline public
Rust client, compiles native with C++17 -O2 and pkg-config modsecurity, and reuses
these exact physical fixture files for both. Builds need the lockfile's cached crates;
absence is an environment failure, not a compatibility result. See allowlisted
`results/versions.txt` and `native-build-settings.txt`; no environment dump exists.
Initial Rust build used offline Cargo (client lock generated from the product lock).
Subsequent `cargo build --locked --offline --manifest-path .../client/Cargo.toml`
passed on the same source and dependency configuration. Native build passed.
No product test suite, Clippy, formatting, coverage, or workspace build is claimed.

Native default stderr also emits existing server-log text for these pass/log matches.
It is retained raw, including synthetic native unique IDs and matching offsets. The
comparison projection excludes native wording/offsets/unique IDs; rule/transaction
association is maintained by config, input order, and ordered public messages.
`normalize_logs.py` separately maps each native unique ID to its config/input transaction
label and retains a normalized stderr record; repeated IDs on a line map identically,
distinct transactions/configs are never combined. No full process environment,
credentials, real addresses or external requests were collected.

## Requested production-checkpoint AFTER
Measured exact clean detached endpoint `3b4eea96a265944281ee137bdb1d561dabaddc46`.
Source transfer job `job-0000000000004141` asserted that HEAD and exported only
base..HEAD as a Git bundle; downloaded artifact `42ad5eaa-fd91-4032-b14b-9bea67bd1ff3`
(SHA256 `2051625a3f8cf0535bb8f9eff96d7ced9ed2bbe934e45f94405363ced553b96b`).
The local clean clone fetched this bundle and asserted/printed the exact endpoint;
its product tree remained unmodified. Rust client source and dependency lock were
byte-identical to BEFORE, with only the disposable client's dependency path adjusted.
Build: `cargo build --locked --offline --manifest-path /tmp/T2199-pairs/after-client/Cargo.toml`
passed in dev profile. `results/after-rust-build.log` retains the build output.
No product tests, Clippy, formatting or workspace check were run or claimed by Designer.

Only Rust was replayed. Existing native/BEFORE observations were reused, not rerun.
All 18 AFTER loads accepted; all 126 header/body phase pairs completed. All 126/126
ordered declared message projections agree with the preserved native observations;
zero differences. The four previously discriminating ById/both observations now use
`ARGS:added=apple` / `ARGS:addon=quince`; the separate later rules also observe
`ARGS:added` / `ARGS:addon`. All other 122 projections retain their prior agreement.
`results/after-comparison.json` contains the full normalized paired records;
`after-*.raw` and `after-*.stderr` retain observed outputs. The report's `after` label
means exactly the SHA above, and `before` means exactly the recorded task base.

### Physical-file preservation limitation
The execution workspace's `/tmp` was reset between the source-job turn and this
turn. Original scratch physical files/inodes therefore did NOT survive. BEFORE
source/inputs/results were restored from immutable source-only evidence artifact
`2ef8bf3e-d037-4922-b804-8cad5d6b96c2`, downloaded with verified SHA256
`1f4381fc7f0109e3fb4212432a0ed5d51668a15a093ab70f849d8d63b674a89a`.
The restored fixture bytes are exactly the archived ones, not regenerated or similar
rules. AFTER used those restored files directly. This meets byte identity but does
not establish uninterrupted physical-file identity across turns; that requested
preservation condition is unmet and is explicitly not claimed. Current fixture
hashes are in `results/after-input-sha256.txt`. This limitation does not change the
observed values but must accompany any use of this evidence.

Reproduce AFTER without repeating native/BEFORE: run
`bash REPLAY_AFTER.sh /path/to/local/repo-containing-exact-after-sha` from the extracted
combined evidence. Existing `REPRODUCE.sh` remains the optional full paired rerun.
No source instrumentation, interventions, network traffic or product modifications.
This is participating Designer author evidence, never independent verification.

## 中文摘要
本报告属于作者团队证据，不是独立复验。基线为
`7f4af0d951bcc483472c7a8b067d15ef70ee73d9`，修复后实测为
`3b4eea96a265944281ee137bdb1d561dabaddc46`。18 份普通水果 pass/log
配置、126 个事务：基线 122 项一致、4 项 ById/both 消息及后续赋值观测不同；
修复后 126 项声明的有序消息投影全部一致。两个阶段的规则加载和请求阶段均完成。
限制：跨轮 `/tmp` 被重置，因此原物理文件未持续存在；本轮从校验后的原始证据归档
恢复完全相同的规则、输入和既有观测，只重跑 Rust AFTER。不能声称跨轮 inode 连续。
结论仅限报告列出的公开接口和消息投影，不代表完整兼容性或独立验收。
