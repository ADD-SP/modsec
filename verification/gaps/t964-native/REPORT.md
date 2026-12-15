# T-964 native transformation-update measurements

Scope: participating design input only, NOT independent Rust verification. No repository edits. No Rust tested. Only synthetic offline fruit headers, direct public C++ API calls, no instrumentation, network calls, security cases, or live data.

## Reproduction

Extract this archive into a scratch directory in the supplied kon-modsec:swarm-v2 environment. Run `cd t964-native && ./run.sh`. No downloads are needed. The executable C++ client is `client.cc` (a built `client` is also retained); `generate.py` writes all exact `.conf` inputs; `run.sh` records the exact compilation and execution commands. To run just the basic after-declaration case: `./client update_after__apple.conf`. That file itself contains the complete configuration. Input path is the public `addRequestHeader("X-Fruit", fruit)` API, not a URI argument. Each accepted configuration gets four fresh transactions in order: Apple, apple, APPLE, Pear; all use `processURI("/fruit", "GET", "1.1")` (URI, method, version), Host fruit.local. The complete source records connection and header phase calls. Nothing sends traffic. Loopback addresses are transaction metadata only.

The first rule ID is 96401; operator is `@streq` against the suffix of the filename (apple/APPLE/Apple). A match sets `tx.fruit_label=ripe`, emits `fruit=%{MATCHED_VAR}` and logdata `value=%{MATCHED_VAR}`. Rule 96402 separately matches TX:fruit_label against ripe, emitting downstream=ripe and label=ripe. Both are phase 1 pass/log rules. SecRuleEngine is On. SecDefaultAction is explicitly phase:1,pass,log plus any listed transformation. Rule 96402 uses t:none to isolate its label check from defaults. Client reads retained public tx.m_rulesMessages through rule_message.h, printing m_rule.m_ruleId, m_message, m_data in order. No callbacks, internal instrumentation, or internal state access are used.

## Results

60 configs: 54 accepted (`load` returns 2), six rejected (`load` returns -1). All 216 executed transactions return 1 from processConnection, processURI and processRequestHeaders. Exactly 54 transactions match; every match yields ordered messages [96401,96402]; every miss yields zero messages. Pear always misses. `summary.txt` gives all 60 outcomes; `raw.txt` retains exact public API output; `raw-stderr.txt` retains upstream's existing unmodified server logs including nondeterministic IDs. These raw files are not normalized. `summarize.py` checks return values, message association and downstream label; no compatibility conclusion relies on HTTP status alone.

For input Apple, below is the sole matching target spelling. Every lowercase/uppercase result also holds for inputs apple and APPLE. An unchanged result means each spelling matches only itself, not a forced common spelling.

| Fixture prefix | Default | Original rule | Update(s), in declaration order | Result |
|---|---|---|---|---|
| baseline | - | - | - | unchanged |
| update_after | - | - | lowercase, after rule | apple |
| update_before | - | - | lowercase, before rule | apple |
| original_upper_update_lower | - | uppercase | lowercase | apple |
| default_upper_update_lower | uppercase | - | lowercase | apple |
| default_lower_original_upper_update_lower | lowercase | uppercase | lowercase | apple |
| original_upper_update_reset_lower | - | uppercase | none,lowercase | apple |
| default_upper_update_reset_lower | uppercase | - | none,lowercase | apple |
| original_upper_update_lower_reset | - | uppercase | lowercase,none | APPLE |
| default_lower_original_reset_upper_update_lower | lowercase | none,uppercase | lowercase | apple |
| update_twice_lower_upper | - | - | lowercase ; uppercase | APPLE |
| update_twice_upper_lower | - | - | uppercase ; lowercase | apple |
| update_twice_lower_reset | - | - | lowercase ; none | unchanged |
| update_twice_reset_lower | - | uppercase | none ; lowercase | apple |
| default_upper_update_reset | uppercase | - | none | APPLE |
| original_upper_update_twice_lower_reset | - | uppercase | lowercase ; none | APPLE |
| original_lower_update_reset | - | lowercase | none | apple |
| missing_id | - | - | lowercase for absent ID 96499 | unchanged |

Commas are actions in ONE update directive; semicolons are separate update directives. Repeated updates append in encounter order, rather than last-directive replacement. Update transformation sequence runs after defaults/original. Crucial distinction: t:none in the UPDATE sequence suppresses transformations preceding the last none in the combined update sequence, but DOES NOT undo default/original transformations already applied. Thus original uppercase + update lowercase,none stays APPLE, not Apple. Original uppercase + two updates lowercase then none also stays APPLE. A t:none in the ORIGINAL rule retains its own reset behavior; do not flatten original/default/update sequences into one global reset list.

Before/after declaration both work. A well-formed update for a missing ID is accepted and has no effect on existing rule 96401; it is NOT a missing-ID error. `t:fruitUnknown` is rejected both before and after declaration, with `Expecting an action, got: t:fruitUnknown` (full original position/message retained). Accepted files have empty parser error.

On every lowercase match, message is exactly `fruit=apple`, data `value=apple`, followed by `downstream=ripe`, data `label=ripe`. Uppercase/unchanged cases use their actual matched spelling in the first message/data. This demonstrates update transformations affect the actual operator input and MATCHED_VAR observation, not just stored syntax.

## Environment and unchanged-source evidence

`environment.txt` records UTC time, OS, compiler, Python, pkg-config flags/version, dynamic dependencies, configuration flags, relevant environment and Apache-2.0 license text. Runtime reports ModSecurity v3.0.17 (Linux); pkg-config reports 3.0.17. Runtime library resolves to /usr/local/lib/libmodsecurity.so.3. Installed and build-tree library SHA-256 both equal e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0. Tarball SHA-256 equals required f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. All 483 distributed src/ and headers/ .cc/.h/.yy/.ll files byte-compare equal to the release archive, including the relevant parser, rule executor and exception handling sources; `source-provenance.txt` records checks. Configure flags: --prefix=/usr/local --disable-static CXXFLAGS='-O1 -g0' CFLAGS='-O1 -g0'. Exact compiler/runtime dependency evidence is included. No upstream patches or project production FFI were introduced.

Read-only source review after measurement explains the reset distinction: src/rule_with_actions.cc executeTransformations executes defaults/original then separately counts update none markers and executes the update suffix. src/rules_exceptions.cc loadUpdateActionById retains pre-match actions without requiring target declaration. This explanation is supplementary; results above are measured on the unchanged library.

Sources/license/advisory check: release source and installed library provenance checked as above; local Apache-2.0 LICENSE read. Bundled public CHANGES advisory references and SECURITY.md were read and retained (`upstream-CHANGES-excerpt.txt`, `upstream-SECURITY.md`). This is only an offline review of release-bundled advisory references, not a claim of a complete current advisory database search or a security assessment. No advisory cases were reproduced. No network was used, no dependencies introduced/updated, no cargo audit/deny invoked or required. Rust dependency admission is not implicated.

## Limits / implementation handoff

Measured only simple unchained phase-1 rules, built-in lowercase/uppercase/none, exact streq, one header value, match messages, setvar and downstream TX label. Not measured: chains, multiMatch, multiple load calls/include boundaries, extension transforms, other updated actions, intervention/logging phase, or origin metadata beyond original source lines in native logs. Uppercase serves solely as an ordinary fruit-spelling order discriminator. Existing chain/multiMatch/other-action semantics must remain protected by the author's regressions; this artifact does not independently verify them. No Rust before/after results or §5.5 paired Rust gap closure are claimed. Author should preserve these fixtures and pair them with public Rust outcomes in the implementation PR.
