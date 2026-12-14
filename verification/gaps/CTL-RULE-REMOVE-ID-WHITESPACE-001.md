# CTL-RULE-REMOVE-ID-WHITESPACE-001

- Category: semantic difference (load acceptance)
- Status: confirmed; public grammar mismatch, fix required
- Discovered against: `304343b004277afab15e22067e1338b5af7e9824`
- Original report: PR #121 comment `7709380638`
- Scope: local offline syntax-loading checks only; no security rules or live traffic.

## Evidence and reproduction

Native ModSecurity v3.0.17 was loaded via `pkg-config` (reported version `3.0.17`) and the public C++ `modsecurity::RulesSet::load` API. Minimal source template:

```apache
SecRuleEngine On
SecAction "id:1,phase:1,pass,nolog,ctl:ruleRemoveById=VALUE"
```

| `VALUE` | v3.0.17 load | Result |
|---|---:|---|
| `8101 8103-8104` (unquoted list) | -1 | `Expecting an action, got:   8103-8104\"` |
| `'8101 8103-8104'` (single-quoted list) | -1 | `Not a number or range: '8101 ` |
| `"8101 8103-8104"` (double-quoted list; the rule source contains literal double-quote delimiters, with no backslashes) | -1 | `Expecting an action, got:  ctl:ruleRemoveById=\"8101 8103-8104\"\"` |
| `8101 nope` (invalid unquoted token) | -1 | `Expecting an action, got:   nope\"` |
| `8101` | 1 | accepted single numeric ID |
| `08101` | 1 | accepted numeric syntax with leading zero |
| `8103-8104` | 1 | accepted inclusive range |

Quoted forms do not make the list legal. With unquoted whitespace, the native action scanner ends the ctl value and interprets the next token as an action. In single quotes, the quote is not a value-quoting mechanism for this action grammar; it reaches the ID/range validator (which reports a non-number). In double quotes, tokenization instead rejects the malformed action. Thus the discrepancy is public action syntax/tokenization, before runtime action execution; this is not evidence of an action-lowering/runtime mismatch.

At origin `304343b004277afab15e22067e1338b5af7e9824`, both listed Rust public-load/runtime regressions accepted the unquoted list and exercised skipping behavior. The fix changes compiler validation to reject any ASCII-whitespace-containing `ruleRemoveById` value; action dispatch and runtime selection remain unchanged. Current regression retains the historical runtime controls and asserts malformed quoted/unquoted syntax is rejected. Native single-ID and range controls load. Rust public runtime coverage now exercises an inclusive `7013-7014` range via `SecAction ... ctl:ruleRemoveById=7013-7014`: both endpoint rules are skipped, while the single-ID hit/miss and fresh-transaction controls remain covered.

Reproduce native observations with the temporary public-API probe, iterating exactly the table values:

```sh
g++ /tmp/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe && /tmp/probe
```

Rust coverage: `cargo test -p modsec --test phase1 ctl_rule_remove_by_id -- --nocapture`. `ctl_rule_remove_by_id_rejects_bad_ids` permanently checks unquoted list, invalid token, and both quoted list spellings reject; single-ID and inclusive-range runtime behavior are tested in `ctl_rule_remove_by_id_is_ordered_and_transaction_local` and `secaction_ctl_rule_remove_by_id_runs_at_runtime`, respectively.

## Minimal counterexample

```apache
SecRuleEngine On
SecAction "id:1,phase:1,pass,nolog,ctl:ruleRemoveById=8101 8103-8104"
```

Expected compatibility behavior: reject at load, consistent with native tokenization. Existing Rust runtime controls and single-ID/range hit/miss/fresh-transaction cases must remain covered; preserve this case and evidence when correcting its expected load result. Native evidence above is from v3.0.17; no claim is made about broader rule execution.

Probe implementation used with that command (the string literals are the exact `VALUE` column values):

```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
int main() {
  modsecurity::ModSecurity engine;
  for (const char *value : {"8101 8103-8104", "'8101 8103-8104'",
       "\"8101 8103-8104\"", "8101 nope", "08101", "8103-8104", "8101"}) {
    std::string rules = std::string("SecRuleEngine On\nSecAction \"id:1,phase:1,pass,nolog,ctl:ruleRemoveById=")
        + value + "\"\n";
    modsecurity::RulesSet set;
    int result = set.load(rules.c_str());
    std::cout << value << " => " << result << " " << set.getParserError() << "\n";
  }
}
```
