# T-860 native decimal-ID observations

## Scope / 范围

Participating design measurement only, not implementation, Rust testing, independent verification, acceptance, or Gap closure. Native public C++ API against the unchanged installed ModSecurity v3.0.17, local synthetic fruit labels only. No native source changes, instrumentation, network traffic, live targets, or repository edits. The Rust author retains implementation ownership. No conclusion about the Rust head is made here.

本报告仅为参与设计者的原生测量，不是 Rust 实现、独立复验、验收或 Gap 关闭。仅使用未修改的 v3.0.17 公开 C++ 接口与离线合成水果标签；未修改原生源码，未插桩，未产生网络流量，未编辑项目仓库。Rust 修改由作者负责。

## Reproduce

Extract the bundle to `/tmp`, producing `/tmp/native-id`. In the specified reference image:

```sh
cd /tmp/native-id
bash run.sh
./client fixtures/id_7730636769.conf
./client fixtures/original_method_7730636769.conf
./client fixtures/pair_removal_static.conf
./client fixtures/pair_removal_ctl.conf
```

`run.sh` contains the exact compiler invocation, regenerates every config using `generate.py`, executes each input config through `client.cpp`, saves unnormalized stdout/stderr to `raw/<case>.txt`, and runs `summarize.py`. Final measured run: **139 fixture outcomes retained; measured invariants passed**. These are targeted measurements, not a random-count or independent-verification claim. Some fixtures intentionally repeat the same semantic input under separate names.

Configuration path is the single argv argument, read verbatim and passed to public `RulesSet::load(text, path)`. No Include, remote loading, external rules, or environment-specific rule sources. Common configuration:

```apache
SecRuleEngine On
SecRequestBodyAccess On
SecResponseBodyAccess Off
SecAuditEngine Off
```

Representative readback input (`fixtures/id_7730636769.conf`):

```apache
SecRule RULE:id "@rx .*" "id:7730636769,phase:1,pass,log,msg:'apple',logdata:'apple:%{MATCHED_VAR}',setvar:tx.apple=%{MATCHED_VAR}"
SecAction "id:901,phase:2,pass,log,msg:'pear',logdata:'saved:%{TX.apple};own:%{RULE.id}'"
```

The `RULE:id` selector actually evaluates the current rule's ID. The phase-1 matched value is copied to TX and logged later in phase 2. `later_rule_id_<ID>.conf` additionally measures direct `RULE:id` selection in phase 2 after a normal phase-1 orange message, and logs its saved value in a later phase-2 pear message. `original_method_<ID>.conf` is the minimal ordinary REQUEST_METHOD/GET rule without readback actions; both 52004 and 7730636769 are included.

Client input is `processConnection("127.0.0.1",12345,"127.0.0.1",80)`, then **`processURI("/apple", "GET", "1.1")`** (URI, method, version), request headers/body, response headers 200/HTTP/1.1, response body, logging. These are local API calls, not sockets. The client records load return/error, public phase returns, callback strings, intervention, and retained `tx.m_rulesMessages` fields **`m_rule.m_ruleId`, `m_message`, `m_data`** plus `rm.log()`. No ID conversion or narrowing is performed by the client.

## Measured results

All nine isolated positive IDs below load with return 2, produce apple followed by pear, and retain the **full original decimal ID** in `rm.m_rule.m_ruleId` and native callback/log `[id]`. `RULE:id` matches the full decimal text. Apple data is `apple:<ID>`; later pear data is `saved:<ID>;own:`. The phase-2 direct RULE:id fixtures also preserve each original ID. The final `own:` is intentionally empty: `%{RULE.id}` in these action macros did not provide the current rule context, even for small ID 901. Do not mistake this empty expansion for numeric truncation or use it as the readback oracle.

| Original ID | Native stored/host ID and RULE:id text | Same-ID duplicate |
|---:|---:|---|
|1|1|reject|
|52004|52004|reject|
|2147483647|2147483647|reject|
|2147483648|2147483648|reject|
|4294967295|4294967295|reject|
|4294967296|4294967296|reject|
|4294967297|4294967297|reject|
|7730636769|7730636769|reject|
|7732308895|7732308895|reject|

Each exact duplicate returns -1 with a duplicated-ID error. Full value and its positive u32 residue coexist without a duplicate error: 4294967297/1, 7730636769/3435669473, 7732308895/3437341599. Both apple messages retain distinct full IDs. 4294967296/0 rejects because zero is not a valid standalone rule ID, not because the two IDs were proven identical.

Controls: missing ID and ID zero return -1, “Rules must have an ID”; `-1`, `apple`, and empty `id:` reject as invalid ID syntax/value. No rejected configuration is executed. Every accepted fixture's phase APIs returned 1 and final intervention was false/status 200, as expected for pass/log fruit rules. Callback output interleaves with phase output because it runs synchronously during the phase; this is preserved raw.

### Removal selectors are not one uniform width contract

Both `SecRuleRemoveById` and `ctl:ruleRemoveById` accept and suppress the matching 1, 52004, and 2147483647 rule. **Both reject full selectors 2147483648, 4294967295, 4294967296, 4294967297, 7730636769, and 7732308895 at load** with a number/range error. Signed negative projections also reject; do not assume negative wrapping is an accepted alternate selector. Full original large IDs being valid rule declarations does not imply those removal selectors accept the same values.

Two independently measured accepted narrow-selector cases show an observable distinction:

| Rule ID | Selector | Static SecRuleRemoveById | Runtime ctl:ruleRemoveById |
|---:|---:|---|---|
|4294967296|0|apple suppressed|apple retained, full ID|
|4294967297|1|apple suppressed|apple retained, full ID|

`pair_removal_static.conf` declares BOTH 4294967297 and 1 and removes selector 1: **both apple rules are suppressed**, only pear remains. `pair_removal_ctl.conf` with the same pair and runtime selector 1 suppresses **only ID 1**; the full 4294967297 apple and saved value remain. Thus this observed static-removal projection must not be generalized into storage, host message IDs, duplicate identity, RULE:id values, or runtime removal identity. Full 7730636769 and its u32 residue 3435669473 both exceed the accepted positive removal-selector range and reject; their failure is not proof that one would match the other.

### Existing action/target selectors

`SecRuleUpdateTargetById <full ID> "!RULE:id"` accepts every nine-ID test and suppresses apple selection (pear has empty saved value). For IDs above u32, the distinct narrow/signed alternate selector does not suppress the full-ID rule. These observations support full identity for these measured update-target paths, not the static-removal projection.

`SecRuleUpdateActionById <full ID> "setvar:tx.banana=1"` accepts every nine-ID test and yields a later banana message with `banana:1`. A different positive u32 residue does NOT update the full-ID rule (`banana:`). The initially tested `msg:'banana'` update left the apple message unchanged even at small ID 1, so this is preserved as a measurement limitation, **not** used as an ID-selector oracle. The setvar probe establishes an effective small control and an effective full-ID update.

## Environment, provenance, licenses and published advisory records

`environment.txt` preserves date, uname, Debian release, C++/Python versions, pkg-config output, dynamic linkage, source archive and native library hashes, native configure arguments, environment variables, Apache-2.0 license heading, and locally available published CHANGES advisory references. `source-integrity.txt` confirms all six examined relevant source/header files match the pinned archive exactly. Native runtime says `ModSecurity v3.0.17 (Linux)` and pkg-config package name is **modsecurity**, version 3.0.17 (not `libmodsecurity`).

Archive SHA-256: `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Installed native shared object SHA-256: `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`.
Native configure: `--prefix=/usr/local --disable-static CXXFLAGS=-O1 -g0 CFLAGS=-O1 -g0 PKG_CONFIG_PATH=/usr/local/lib/pkgconfig`.

No new third-party or Rust dependency is introduced. The local upstream CHANGES records fixes for CVE-2026-52761, CVE-2026-52747, CVE-2026-42268, CVE-2026-30923, CVE-2025-27110. This is an offline published-record/license/provenance check only, not an exhaustive current advisory audit, any security test, or an assertion of absence of advisories. No advisory reproduction was attempted.

## Source-visible context and limitations

After reproducing the public observations, ordinary source reading found `RuleWithActions::m_ruleId` is int64_t; `src/variables/rule.h` stringifies that value; `RulesExceptions::contains(int)` is a narrower static exception lookup; runtime removal compares the declared ID to transaction exclusion entries. Source also uses floating parsing in rule-ID initialization; **this does not license a claim about arbitrary i64/u64/floating boundaries**. Only the listed decimal values were measured. No instrumentation or source change was needed.

The pilot (`pilot-generate.py`, `pilot-raw/`) used REQUEST_URI with `%{RULE.id}` macros and request-body access Off. It obtained empty macro expansions and did not execute phase 2, even for small positive IDs. It is deliberately retained but superseded by effective direct `RULE:id` selection, MATCHED_VAR capture, request-body access On, and observed later messages. Final claims refer to `fixtures/`, `raw/`, and `summary.json`, not pilot outcomes.

Remaining gaps: no Rust comparison in this assignment; no public Rust API compatibility decision; no independent confirmation; no 64-bit extrema, floating precision boundary, chains, range selectors, update-by-tag/msg, ctl target-removal, skipAfter, audit-file logging, concurrency, or exhaustive syntax coverage. No original §5.5 Gap is closed. The author should preserve the supplied 7730636769 vs 52004 load case and full host/readback cases, explicitly scope any deferred selector/API work, and arrange ordinary independent current-head review/verification. Accepting large IDs without preserving effective observed behavior is not established as sufficient by these measurements.
