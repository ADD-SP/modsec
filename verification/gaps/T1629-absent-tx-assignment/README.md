# T-1629 / #846: participating designer's paired AUTHOR evidence

## English (§5.5)

Measured locally, using unmodified public ModSecurity v3.0.17 C++ API and two executable clients compiled from the same retained Rust client source against **separate source snapshots and target directories**:

* Before: `70b67677794283ddb61deb30f851e4f80b63e4b0`.
* After: `27e5693adf0db832eaf7e3f6e2248fa21067128d`.
* Native release archive SHA-256: `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; pkg-config and public `whoAmI()` report v3.0.17. Installed library unchanged. LMDB disabled; default in-process collection. Configuration/components and linked library paths retained.

### Actual observations

`fixtures/checked-in-exact.conf` is the exact physical concatenated rule bytes of `setvar_global_rhs_projects_absent_tx_as_empty_and_preserves_surrounding_literals` at the after revision. Original Rust test source is retained. It has separate `initcol:global=fruit`, then `setvar:GLOBAL.rind=raw-%{TX.unset}-tail`. No fixture weakening or assertion removal.

Native successfully loads this fixture, returns request-header phase code 1, stores GLOBAL.rind as **present, `raw--tail`**, emits rule 162392 (`raw=1;scalar=`), emits later rule 162393 for GET, and emits distinct absent-label count control 162394. **The message `raw=1;scalar=` is constant text in the exact fixture, not itself a scalar-value measurement.** Stored bytes were measured separately through the public retained collection `resolveFirst` interface. Rust before returns `Err(State(MissingVariable("unset")))`, has no rule messages and no rind assignment. Rust after returns `Ok(Continue)` and matches the native event order/message bytes and retained value. Bare `%{TX.unset}` also creates a present-empty GLOBAL member, not absence.

Adjacent controls (same literal fruit namespace, no external state):

| Assignment source/condition | Native actual assignment effect | Rust before | Rust after |
|---|---|---|---|
| GLOBAL, absent TX, bare | present empty; count 1; later log | MissingVariable | same measured behavior |
| GLOBAL, absent TX, embedded | present `raw--tail`; count 1; later log | MissingVariable | same measured behavior |
| GLOBAL, present-empty TX | present empty; count 1 | same | same |
| GLOBAL, present TX `pear` | present `pear`; count 1 | same | same |
| TX destination, absent / embedded / present-empty / present | present empty / `raw--tail` / empty / `pear`; count 1; immediate and later log | same | same |
| Conditional POST assignment, fresh GET→POST→GET transactions | TX destination absent→`pear`→absent; GLOBAL destination absent→`pear`→retained `pear` | same | same |

Each successful control includes immediate count-zero/one discrimination, a later log with scalar bytes, and separate absent plum count-zero control. All three clients reuse one loaded ruleset and its collection for GET, POST, GET, creating a fresh transaction each time. Each fixture invocation creates a fresh native engine / Rust namespace. Public retained readbacks record presence separately from empty bytes, plus source TX.apple. Initial labels are absent. Present-empty source is explicitly established by the ordinary TX assignment `setvar:TX.apple=%{TX.seed}` while seed is absent; retained readback verifies apple exists and is empty. The two `*-empty-literal-rejected.conf` attempts retain actual native and Rust load rejection for `setvar:TX.apple=`; these are not present-empty success cases.

14 paired configurations: 12 load successfully in native and after (36 transactions each), two reject on both. All 14 after comparisons match on **the recorded observables only**. Four configurations distinguish before from native/after. Machine-readable `results.json` retains every case, exact fixture SHA-256, each phase result, ordered rule messages, and presence/value readbacks. `summary.txt` is generated from raw output. Native stdout and original fallback server logs on stderr are both retained, not replaced by a synthetic callback. Earlier exploratory `raw/native-exact.out` combines streams; authoritative split-stream result is `raw/native-checked-in-exact.{out,err}`.

### Reproduction and provenance

Extract this source-only bundle into a scratch directory, for example `/tmp/t1629-pair`. Then:

```sh
bash /tmp/t1629-pair/reproduce.sh /workspace
```

The repository argument must contain the two exact commit objects; no moving-main lookup or network is used. The script exports both immutable product trees, compiles `clients/native.cpp` with pkg-config's installed v3.0.17, and compiles `clients/rust-{before,after}/src/main.rs` with their retained locks and distinct `targets/{before,after}`. It then supplies each **absolute fixture path** to every executable. To run only the exact checked-in input after building:

```sh
/tmp/t1629-pair/native /tmp/t1629-pair/fixtures/checked-in-exact.conf
/tmp/t1629-pair/targets/before/debug/t1629-pair /tmp/t1629-pair/fixtures/checked-in-exact.conf
/tmp/t1629-pair/targets/after/debug/t1629-pair /tmp/t1629-pair/fixtures/checked-in-exact.conf
```

The retained `reproduce.sh` was additionally executed successfully from a separate `/tmp/t1629-repro` scratch extraction (exit 0), rebuilding both clients and reproducing all 14 comparison outcomes. This is an author rerun, not independent verification.

Original measurement used `/tmp/t1629-target-before` and `/tmp/t1629-target-after` as separate Cargo targets; successful initial offline build and later `--offline --locked` build logs are retained. Build: both client configurations and C++ succeeded. Test suites, Clippy, and formatting: **not run; not claimed** (measurement-only assignment). No production source edits or GitHub writes; primary repository remains clean. Bundle excludes binaries, Cargo targets and exported product trees; sources, locks, fixtures, raw text and commands remain. `measured-product-delta.patch` is an informational export of the measured existing engine delta, not a new patch.

No new registry versions were introduced by clients; product locks are identical. Offline Cargo metadata records sources and licenses for all 38 registry packages. `source-checks/` explicitly preserves prior checked-in published-advisory metadata for these exact versions (all 38 covered), plus packaged official release notes and Apache-2.0 license. This is **inherited local advisory metadata, not a fresh online check**; no present-day absence-of-advisories claim. No cargo audit/deny requirement imposed; no dependency admission or version-age revalidation claimed.

### Limits / classification

Participating designer/author evidence, **not independent §5.1 confirmation or review**. Narrow assignment RHS projection evidence only. It does not establish arbitrary missing-variable/error suppression, unbound GLOBAL behavior, invalid/unsupported variable handling, or complete compatibility of #831/#835/#839. Those distinctions/regressions must remain with the author; no global fallback is justified. Public APIs only, no instrumentation. Read-only library use; client rules perform the stated ordinary assignments. No production libmodsecurity link introduced, backend/storage work, external data, credentials, real identities, sessions, live interactions, network calls, disruptive actions, security tests, attacks or vulnerability discovery. Synthetic URI `/fruit` and API-only setup addresses do not initiate traffic. Only request-header phase and retained ordinary labels/messages were compared; no body/response/later-phase, expiry, concurrency or unrelated API behavior claims. Original native stderr includes nondeterministic transaction IDs; raw stderr retained, not used for byte-equivalence. Machine normalization maps native phase return 1 and Rust Ok(Continue) to successful phase and compares load acceptance, ordered message contents and public readbacks; error wording is not equated.

## 中文（§5.5）

本材料是参与设计者提供的**作者实测证据，并非独立复验或审查**。原生端为未经修改的本地 ModSecurity v3.0.17；Rust 客户端从同一保留源码编译，分别使用固定修复前 `70b67677794283ddb61deb30f851e4f80b63e4b0` 与修复后 `27e5693adf0db832eaf7e3f6e2248fa21067128d` 的独立源码目录和 Cargo target。环境、依赖、构建日志、精确规则字节及两端原始输出均已保留。原生发行包 SHA-256 见英文版；pkg-config 与公开运行时版本均为 v3.0.17，LMDB 禁用，仅进程内集合。

`fixtures/checked-in-exact.conf` 精确保留新增 Rust 回归测试拼接后的物理字节，独立初始化 fruit，再执行 `GLOBAL.rind=raw-%{TX.unset}-tail`。原生加载成功、请求头阶段返回 1，公开集合读取证实 rind **存在且值为 raw--tail**，随后出现 162392、GET 下的后续规则 162393、以及独立缺失 plum 计数控制 162394。注意精确夹具中的 `raw=1;scalar=` 是常量消息，不是标量测量；实际标量字节来自公开保留集合读取。修复前 Rust 返回强类型 MissingVariable("unset")，无消息且未赋值；修复后 Ok(Continue)，消息顺序、内容及保留值与原生相同。裸缺失宏写入存在的空值，并非删除或保持不存在。

相邻 GLOBAL/TX 目标控制覆盖缺失源、带前后文字、已存在空源、非空 pear，以及 GET→POST→GET 三个新事务中的条件赋值与未命中。TX 目标条件赋值依次为不存在→pear→不存在；GLOBAL 同一字面命名空间则为不存在→pear→保留 pear。成功控制均包含立即计数、后续标量日志、独立 plum 缺失计数和公开存在性/字节读取。每个配置从新引擎/命名空间开始，同配置复用规则集与集合。空源通过普通 TX 赋值 `%{TX.seed}` 建立，公开读取确认存在且为空；两份 `empty-literal-rejected` 则保留空 RHS 字面赋值在两端被拒绝的尝试，不能算作成功空值案例。

共 14 组配置：12 组加载成功，每端运行 36 个事务；另外两组两端均拒绝。修复后在记录的观测项上全部一致；其中四组区分修复前版本。`results.json` 按例保存完整观测与规则哈希，`summary.txt` 为汇总。原生标准输出和默认服务器日志标准错误分开保存；早期 `native-exact.out` 为混流探索结果，权威精确夹具结果是 `native-checked-in-exact.{out,err}`。

复现：将源码包解压到 `/tmp/t1629-pair`，执行 `bash /tmp/t1629-pair/reproduce.sh /workspace`。仓库需包含两个固定提交对象；脚本离线导出源码、编译公开 C++ 客户端与两个锁定 Rust 客户端，并逐个传入规则绝对路径。只运行精确夹具的三个命令见英文版。原始测量使用两个独立 `/tmp/t1629-target-{before,after}`。两端构建成功，包括 Rust offline locked 构建；未运行也不声称测试集、Clippy 或格式检查。未修改永久仓库或 GitHub。包不含二进制、target 或产品导出树；保留源码、锁文件、输入、原始文本与命令；产品补丁文件只是现有受测差异的导出。

客户端未引入新注册表版本，两个产品锁文件相同。离线元数据记录全部 38 个注册表依赖的来源及许可证，并明确保留此前仓库中对应版本的公开公告元数据和官方发行说明/许可证；这不是本次在线更新查询，不声称当前没有公告，不要求 cargo audit/deny，也不声称重新完成依赖准入/发布时间核验。

范围仅限普通赋值 RHS 的缺失 TX 投影，不推导通用错误吞并，不推导未绑定 GLOBAL、无效/不支持变量的行为，亦不声称完整验证 #831/#835/#839。作者仍须保留相关区分及回归，不能据此加入全局回退。仅公开接口、无插桩、无生产链接变更、无后端或存储工作、无外部数据、凭据、真实身份、会话、网络交互、阻断动作、安全测试、攻击或漏洞发现。API 中合成地址与 URI 不产生流量。只比较请求头阶段和普通保留标签/日志，不覆盖其他阶段、过期、并发或无关接口。原始 stderr 的非确定事务 ID 保留但不作字节等价依据；机器比较仅规范化成功阶段和加载接受性，并保留比较消息顺序/内容与公开读取结果，不要求错误措辞相同。

复现脚本另已在独立的 `/tmp/t1629-repro` 临时解压目录实际执行成功（退出码 0），重新编译两个客户端，重现全部 14 组比较结果；仍属作者重跑，不算独立验证。
