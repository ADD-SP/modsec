## Independent fresh integrated comparison — #1102

I verified the **actual product checkout** with `git rev-parse HEAD`: `2063a58f666dc72eb66b32a7314c35624acbca9f`. PR #1102 is merged and its published head remains `09157437e58cef5c5e0c6e894f62be29781f147b`. This is a new integrated AFTER execution, **not** a new BEFORE or a replay of author results.

I located the new `compiled_metadata_native_fixtures` severity regressions and checked-in native source, then independently wrote and compiled C++/Rust public-API consumers. Native uses installed, unmodified ModSecurity v3.0.17 (`pkg-config` and runtime `whoAmI` verified; official archive SHA matches appendix A). Rust consumer compiled with normal `cargo build/run --locked -p modsec --example t2311_pair`.

**Executed 72 shared physical fixture files in both clients**: the exact published `26_rule.conf` and `26_action.conf` negative examples, plus 70 new configurations. Fresh cases use PATCH /quince and IDs 231101/231109, 231201, 231301/231302/231309, with fixed quince/plum/apricot labels. Coverage: direct numeric 0–8, eight textual labels and mixed case, quoted/unquoted -1, omitted severity, substituted severity syntax, phase-1/2 defaults and explicit override. Each accepted ruleset is reused for PATCH / GET / PATCH. Both clients read the same absolute file, receive identical headers, empty bodies, HTTP versions and response 200, and execute phases 1–5 in order. Public method-match/8-retention known-answer controls confirm native processURI argument order.

### Observed results
- **72/72 load decisions agree**: 60 accepted, 12 rejected. Exact published -1 cases and fresh nearby negatives reject on both sides. Dynamic severity syntax rejects at load; no runtime-substitution success is claimed.
- **180 transactions per client**, 346 ordered message pairs. IDs, counts/order, phases, text and logdata agree.
- **185 exact message pairs; 161 differ only in native severity 0 versus Rust None.** No absent-as-zero normalization was applied.
- All 900 native phase returns were 1; all 900 Rust returns were `Ok(Continue)`. Raw statuses remain separate. Conclusions use actual public messages and macro effects, not phase integers alone.

### Omitted severity remains an open public-message distinction
Minimal new shared input:
```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq PATCH" "id:231201,phase:1,pass,log,msg:quince,logdata:'pear=%{RULE.severity};plum=%{HIGHEST_SEVERITY}'"
```
Matching PATCH actually yields:
```text
native: message|231201|1|0|quince|pear=;plum=255
Rust:   message|231201|1|None|quince|pear=;plum=255
```
Appending `severity:0` instead yields **severity 0 and `plum=0` on both sides**. SecAction controls corroborate this.

Native `m_rulesMessages` is publicly read through installed `modsecurity/rule_message.h`; its public `errorLog()` also actually renders `[severity "0"]` for the omitted case. Public header initialization/reset explains that fallback. Thus omitted native message zero is observable, **but does not mean an explicit Emergency/zero action executed**. The highest-severity distinction demonstrates why globally equating omission with explicit zero is wrong. Keep this residual open for a message-projection decision/fix separately from execution severity; this study does not close it or claim exact equivalence.

### Evidence and checks
Final source-only evidence artifact: `1caacdf5-3e33-4844-9fff-6614aadbaa40`, SHA-256 `5d6cfdd601962608264b1df39f06632675ff7cba3abdab9cb59cdf63f41d3992`. It preserves both final executable sources, all 72 shared fixtures/hash manifest, fresh stdout/stderr, normalized observations without collapsing None, independent drivers, build/test logs, allowlisted version/optional-component metadata and isolated source-compilation reproduction commands. Local durable copy: `/tmp/T-2311-final-source-evidence.tar.gz`.

Separately executed:
- Rust/native consumer builds: passed; Rust build actually compiled modsec.
- `cargo test --locked -p modsec --test compiled_metadata_native_fixtures`: **6 passed**.
- `cargo test --locked -p modsec --test phase1 three_independent_transactions -- --exact`: **1 passed**, 101 filtered; source verified original GET/POST/GET /example, ID 1001/403 regression.
- Clippy, formatting and workspace suite: not run.

No product edits, instrumentation, live traffic, intervention API calls, adversarial/policy corpus or credential work. Default scratch preheating was used; no uncached full-workspace claim. Native public formatting is observational evidence, not a Rust-formatting comparison. Host-log delivery, audit serialization, unexposed/internal sequencing and broad compatibility remain untested. **Not final acceptance.**

<!-- kon-swarm:be8f543eba869ee07f817240a21072bc415bb2f37df884e78fa9c76e31357f0f -->