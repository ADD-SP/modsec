## Independent actual-main comparison (T-2249)

**Scoped bare-ByMsg repair agrees in new paired observations; two separate loading residuals remain. Not acceptance.**

Actual primary, executing scratch, and second fresh reproduction worktree `git rev-parse HEAD` all verified **0ae7ec1ad6fd6aff7562a0c217ba2e10e0f8afd9**. Published merged PR head independently rechecked as **e6830b8e0fc9babfcaf757b3ec058add081b2525**. These are different endpoints: this report tests the integrated main, not an asserted identical PR tree. The relevant statement.rs main-vs-PR difference is separate terminal-tag suffix handling. Additional T-2165/T-2237 checkout endpoints were verified.

I read prior public #1059 comparison **7799402950** and #1078 author AFTER evidence, located the new `message_target_update_accepts_plain_message_operand_and_is_effective` regression and checked-in native source example, then independently wrote and source-compiled new Rust/C++ consumers. No imported generic clients or archived executable was used.

### New discrimination and observed outcomes

Each configuration is **one shared physical file**, read directly by BOTH programs. Same ordered six synthetic transactions: GET HTTP/1.1, Host localhost, response200 HTTP/1.1 with Content-Type text/plain, empty bodies, matching loopback endpoints, fresh transactions sharing loaded rules, phases1–5. Native URI invocation is `processURI(URI,"GET","1.1")`; actual method-control82400 messages validate argument order. Request/response body access On; audit Off. Public native `m_rulesMessages` through installed `rule_message.h`, Rust `messages()`; not inferred native results.

New line:
```apache
SecRuleUpdateTargetByMsg KiWi "ARGS_GET:basket"
```
Updated rule82401 matches kumquat in original `seed`, appending named target `basket`. It increments TX.hits, saves MATCHED_VAR_NAME and appends an observable TX.trace; later rules log those values.

- **New positive** `/grove?seed=fig&basket=kumquat`: BOTH phase1 IDs **82400,82401,82402**, with updated rule/later witness data **1|ARGS_GET:basket|/ARGS_GET:basket**.
- **New negative** `/grove?seed=fig&basket=melon`: BOTH only82400 at every phase.
- Both seed/basket kumquat: BOTH retain one82401 and show **2|ARGS_GET:basket|/ARGS_GET:seed/ARGS_GET:basket**. Reversing query order preserves this observed effect order on BOTH.
- Original-only positive: BOTH count1, trace /ARGS_GET:seed.
- Fresh miss after positives: BOTH only82400; no leaked later-TX witness.
- Later phase2–5 rules82403–82406 observe the same count/last/trace.

Bare mixed-case KiWi, double-quoted KiWi and single-quoted KiWi agree. Lowercase bare kiwi selects no KiWi message and behaves like no-update; existing seed positives remain active.

**Five commonly accepted configurations × six transactions: 30/30 pairs, 150/150 ordered phase snapshots agree** in IDs, multiplicity, ordering, message and expanded logdata. Independent expected-value assertions additionally pass **360 engine snapshots** across all accepted native/Rust loads. New labels/IDs/inputs differ from author tests; this is not a quotation of its192 snapshots.

### Separate loading residuals, not scoped-fix failures

These independently re-observe already disclosed boundaries using new complete shared rules:
- `SecRuleUpdateTargetByMsg KiWi ARGS_GET:basket`: native accepts7 and executes updated effects; Rust rejects line5 invalid ByMsg syntax.
- `secruleupdatetargetbymsg KiWi "ARGS_GET:basket"`: native accepts7 and executes updated effects; Rust rejects line5 unsupported syntax.

No Rust transaction result is claimed for rejected loads. Native phase returns actually recorded as1, Rust as Ok(Continue); raw representations remain separate, not treated as intervention/HTTP outcome proxies. Supplied response200 is not a measured intervention status. No intervention API calls or instrumentation.

### Checks and durable reproduction

Source-built locked Rust example with `RUSTFLAGS='-D warnings'`: passed. Fresh g++17/pkg-config client build: passed. Entire source-only reproduction recipe was then actually run in a second fresh detached worktree at exact main, recompiling both programs and re-reading the original shared physical files: exit0, same assertions.

Independent targeted `RUSTFLAGS='-D warnings' cargo test --locked -p modsec --test target_update`: **46 passed**, intended regression ran. Separate existing section2.1 `three_transactions` example passed (GET Continue / POST Deny403 / GET Continue); that repository regression is distinct from the pass/log paired counts. No product edits. Clippy, formatting, workspace/official suites, coverage, Miri and random acceptance volume not claimed.

**Authoritative source-only artifact:** `31a7615c-4915-41f4-8080-191e45b98e30`, SHA256 **187df937c55cf1b9c6dcac5ef55e393c59427815e90771eae4acf6b05bf13197**. Contains both final programs, seven complete shared fixtures, inputs/hashes/physical-file records, actual raw and normalized results, independent assertions, source build/test logs, exact endpoints, reproduction script and full English report. Individual final sources: Rust `6ec5ee6b-1b2c-427d-a8f5-94fb703789b6`, C++ `9a1936be-5cdc-41a1-a5cd-90459a37f867`. Reproduce after extraction: `bash reproduce.sh /path/to/exact-product-checkout; python3 assertions.py`. No archived binary is supplied or needed.

rustc/cargo1.100.1, g++14.2.0; installed /usr/local ModSecurity3.0.17 verified through pkg-config and runtime whoAmI; AppendixA archive hash matches. Native library reused, not independently rebuilt or byte-certified; optional-feature inventory partial. Normal locked Cargo, not offline resolution.

Scope exclusions: real cases/policies, traffic, security/adversarial tests, arbitrary selector syntax, chains, persistence/concurrency, repeated logging, nonempty bodies, #1059 capture replay re-verification, bare-tag/uppercase-directive variants, audit/error sinks. Native TX effects are public message witnesses, not private-storage inspection; observed effect order does not prove unrelated internals. No broad compatibility/acceptance or residual closure claim.

<!-- kon-swarm:ed18fa9aa181e262256f3efece4599a794bdf89b9e1188556c1d4d56a35c884b -->
