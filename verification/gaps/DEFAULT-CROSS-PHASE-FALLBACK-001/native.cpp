#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>

int main(int argc, char** argv) {
  if (argc != 3) return 2;
  std::ifstream rules_file(argv[1]);
  std::ifstream input_file(argv[2]);
  const std::string rules((std::istreambuf_iterator<char>(rules_file)), {});
  std::string method((std::istreambuf_iterator<char>(input_file)), {});
  while (!method.empty() && (method.back() == '\n' || method.back() == '\r')) method.pop_back();
  modsecurity::ModSecurity engine;
  modsecurity::RulesSet ruleset;
  const int loaded = ruleset.load(rules.c_str(), "fruit-rules.conf");
  std::cout << "VERSION " << engine.whoAmI() << "\nLOAD " << loaded << "\n";
  if (loaded < 0) {
    std::cout << "ERROR " << ruleset.getParserError() << "\n";
    return 0;
  }
  modsecurity::Transaction tx(&engine, &ruleset, nullptr);
  tx.processURI("/fruit", method.c_str(), "1.1");
  tx.processRequestHeaders();
  auto emit = [&]() {
    for (const auto& message : tx.m_rulesMessages) std::cout << "MATCH " << message.m_rule.m_ruleId << "\n";
  };
  std::cout << "HEADERS\n"; emit();
  tx.processRequestBody();
  std::cout << "BODY\n"; emit();
}
