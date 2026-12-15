# Bounded level-four diagnostics: retained reproduction

This fixture documents the synthetic GET/POST fruit-marker comparison for T-1264. Run from a fresh private temporary directory with the local ModSecurity v3.0.17 installation; no network traffic is used. `rules.conf` uses a relative debug destination so logs stay inside the temporary directory. The Rust paired regression is `crates/modsec/tests/debug_log_level.rs::level_four_pairs_fruit_message_markers_with_the_matching_transaction` and writes under an OS temporary directory.

## Native runner

Save this file as `client.cc` beside a copied `rules.conf`; compile with `c++ -std=c++17 client.cc $(pkg-config --cflags --libs modsecurity) -o client`, then run `./client`. The raw stdout/stderr and resulting debug log are retained as separate files from the assigned isolated run when available. Native diagnostics are not asserted to have the Rust implementation's event vocabulary; the comparison is limited to transaction/message association for these harmless pass/log labels.

```cpp
#include <iostream>
#include <memory>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

int main() {
  modsecurity::ModSecurity engine;
  modsecurity::RulesSet rules;
  if (rules.loadFromUri("rules.conf") < 0) {
    std::cerr << rules.getParserError() << "\n";
    return 1;
  }
  for (const char *method : {"GET", "POST"}) {
    auto tx = std::make_unique<modsecurity::Transaction>(&engine, &rules, nullptr);
    tx->processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    tx->processURI("/", method, "1.1");
    tx->addRequestHeader("Host", "localhost");
    tx->processRequestHeaders();
    tx->processLogging();
    std::cout << "completed:" << method << "\n";
  }
}
```

The retained Rust regression additionally asserts exactly one retained matching rule-message association per transaction, no cross-fruit leakage, phase boundaries, and no literal fruit text in the bounded diagnostic output. Limits: this fixture does not claim full native/Rust log equivalence, full ModSecurity diagnostic coverage, policy/security effects, or concurrent ordering guarantees beyond the implementation's documented append semantics.
