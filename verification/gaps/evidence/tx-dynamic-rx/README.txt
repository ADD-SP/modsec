Native ordinary TX operand study, 2026-12-15.
Only public unmodified ModSecurity 3.0.17 transaction/rules interfaces used.
No repository edits, instrumentation, special regex patterns, corpus, or network traffic.
All addresses are transaction metadata; no sockets are created.

Single ruleset loaded once, reused for two independently constructed transactions:
label=apple,input=apple: TX_APPLE + LITERAL_MATCH + TX_OPERAND_MATCH.
label=pear,input=apple: TX_PEAR + LITERAL_MATCH; no TX_OPERAND_MATCH.
LITERAL_MISS absent in both transactions.
Native load returned 6, parser error empty. Connection/URI/request-header stages returned 1.
Thus @rx %{TX.label} demonstrably expands the ordinary TX label per transaction
in this scope. The known-positive @streq TX readbacks distinguish successful TX
initialization from an empty/unset-variable explanation. Literal apple matches
and literal pear misses under the same configuration and input.

Additional native controls in the same probe: a missing ordinary TX macro loads successfully (load=1), expands to an empty regex parameter, and matches the nonempty input `apple` at request-header phase. A malformed static `@rx` rule is rejected at load (load=-1) with an invalid-regular-expression parser error. These controls are separate rulesets; the absent-TX check is a separate transaction.

Scope: ordinary text apple/pear and one absent TX macro, phase 1. No claim concerning special-pattern, capture, later-phase, or other operator behavior.
Raw logs retained; nondeterministic timestamps, addresses and unique IDs were
not normalized. No comparison to the Rust implementation was performed.

Reproduce in the supplied native image:
  cd verification/gaps/evidence/tx-dynamic-rx
  g++ -std=c++17 -Wall -Wextra -Werror probe.cpp $(pkg-config --cflags --libs modsecurity) -o probe
  ./probe
Environment, exact commands, dependency linkage, source archive hash and raw
output are in results.txt. Source is probe.cpp; original executable is probe.
