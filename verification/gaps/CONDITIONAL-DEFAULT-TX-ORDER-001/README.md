# CONDITIONAL-DEFAULT-TX-ORDER-001

- Category: semantic difference.
- Status: **open; author fix present, independent verification and closure pending**.
- Task: T-2915. Discovery: T-2905 on public main `2c9d05ee4215b1c9bcaa5d5fa764843924c5e774`.
- Original durable artifact: `2845de30-a67f-45f2-b50e-1b653b2b096b`, SHA-256 `cf21017376e89aa6823bf1ca56300c713b2bed5680b741fe0007ea8e0ac8516b`; reduction job `job-0000000000005035`, exit 0. Original full/reduced inputs are copied unchanged to `original-full.conf` / `original-reduced.conf`.
- Author reproduction baseline: public main `e004aee19701ef9de863d23c588474fc4e8ffa43`, descendant of discovery SHA; no earlier engine patch applied. `before.txt` retains fresh independent public-API measurements (nine rulesets, POST/GET/POST each). `after.txt` retains the fixed-engine measurements and additional original/error fixtures. Native host/library is pristine installed v3.0.17; no oracle modification or instrumentation.

## Minimal reproduction and actual results

`minimal.conf` contains exactly:

```apache
SecRuleEngine On
SecDefaultAction "phase:1,pass,nolog,setvar:TX.fruit=pear"
SecRule REQUEST_METHOD "@streq POST" "id:291501,phase:1,deny,status:425,setvar:TX.fruit=apple"
```

Both accept. On each fresh POST, native returns phase result 1 and explicit intervention true/status 425, then reads TX.fruit=`pear`; baseline Rust returns Deny/425 but reads `apple`. Fixed Rust reads `pear`. Fresh GET has no intervention and no fruit on either engine. Native phase result 1 is success, **not** absence of intervention.

Pass, DetectionOnly, SecAction pass/deny controls already agreed. Conditional deny with macro copy/increment and deletion, and conditional redirect, reproduce the skipped defaults on the baseline and agree after the repair. Original full case reads native/fixed Rust fruit=`nectarine`, count=`8`, status 425. The evidence clients run request headers only; the original artifact additionally retains later-stage message witnesses. No assertion about full audit/log text, arbitrary chains, target updates, custom extensions or complete compatibility is made.

## Root cause and bounded general repair

In `compile.rs`, the final phase-default loop appended default TX assignments after the conditional rule's effective Deny/Redirect. The evaluator returns an intervention before reaching those assignments. SecAction already inserted its defaults before disruption after #1403, explaining the controls. Unmodified native `RuleWithActions::executeActionsIndependentOfChainedRuleResult` applies declared assignments, then `executeActionsAfterFullMatch` applies phase defaults before the disruptive action. Generalize the existing insertion position to all compiled rules, without looking at IDs, method, values or fixture names; keep assignment declaration order and phase resolution unchanged. No evaluator/state/unsafe/dependency change.

Three permanent tests in `default_action_groups::default_action_setvar` exercise deny/drop/redirect/allow/pass, defaults before/after declaration, macro and arithmetic order, deletion, DetectionOnly, phase isolation, nonmatch/fresh transactions and retained explicit rejection of currently unsupported/malformed defaults. All three failed on the baseline due to skipped defaults, and all three pass with the fix. Existing tests remain unchanged.

## Commands and environment

From repository root, with inherited Cargo settings (do not replace RUSTFLAGS):

```sh
pkg-config --modversion modsecurity
sha256sum /opt/modsecurity-v3.0.17.tar.gz
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/CONDITIONAL-DEFAULT-TX-ORDER-001/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/conditional-native
cp verification/gaps/CONDITIONAL-DEFAULT-TX-ORDER-001/rust.rs crates/modsec/examples/conditional_default_pair.rs
CARGO_NET_OFFLINE=true cargo build --locked -p modsec --example conditional_default_pair
for f in verification/gaps/CONDITIONAL-DEFAULT-TX-ORDER-001/*.conf; do
  echo "=== $f"
  /tmp/conditional-native "$f"
  target/debug/examples/conditional_default_pair "$f"
done
rm crates/modsec/examples/conditional_default_pair.rs
CARGO_NET_OFFLINE=true cargo test --locked -p modsec --test default_action_groups conditional_
```

Do not use `set -e` around the fixture loop: error fixtures deliberately return nonzero. Each client separately rejects a missing file/argument; neither infers matches from phase return. No generic automatic equality judge is used: raw observations are retained for direct inspection. SecAction and pass/nonmatch fixtures are positive/negative known-answer controls. See `environment.txt` for allowlisted toolchain/library metadata and archive digest. Version: rustc/Cargo 1.100.1, g++ 14.2.0, Linux x86_64; native pkg-config 3.0.17. Archive digest matches Appendix A. No dependency/lock changes (§6.2 introduces zero versions).

## Explicit remaining discrepancies

- `update.conf`: native suppresses declared deny for a setvar-only action update; native runs declared setvar, default copy, then updated setvar. Fixed Rust now runs the default but still intervenes and skips the updated assignment. This is separately tracked in `../TX-ACTION-UPDATE-001/REPORT.md`; it is **not fixed by this PR**.
- `invalid.conf` intentionally probes an existing rejection assertion: despite its filename, native **accepts** a bare `setvar:TX.fruit` and assigns `1`; Rust rejects. Track separately in `../DEFAULT-TX-IMPLICIT-ONE-001.md`. The existing unsupported-path test is preserved, not represented as native-compatible behavior.

No Gap is closed by these author measurements. §2.2 is not met. §6.4 author scope: safe compiler Vec insertion only; no direct unsafe object, FFI signature, contract, resource lifetime, Send/Sync impl or dependency is changed. Independent scope review is requested for indirect reachability; ordinary tests are not substituted for its conclusion.
