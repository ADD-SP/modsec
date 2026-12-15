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
