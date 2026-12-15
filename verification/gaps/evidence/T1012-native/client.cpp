#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <string>
int main(int argc, char **argv) {
  if (argc != 3) return 2;
  modsecurity::ModSecurity engine;
  std::cout << "version=" << engine.whoAmI() << '\n';
  modsecurity::RulesSet rules;
  int loaded = rules.loadFromUri(argv[1]);
  std::cout << "load=" << loaded << " error=" << std::quoted(rules.getParserError()) << '\n';
  if (loaded < 0) return 0;
  std::ifstream inputs(argv[2]);
  std::string uri;
  while (std::getline(inputs, uri)) {
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    int uri_result = tx.processURI(uri.c_str(), "GET", "1.1");
    int headers_result = tx.processRequestHeaders();
    std::cout << "uri=" << std::quoted(uri) << " processURI=" << uri_result
      << " headers=" << headers_result << " messages=" << tx.m_rulesMessages.size() << '\n';
    for (const auto &m : tx.m_rulesMessages) {
      std::cout << "  id=" << m.m_rule.m_ruleId << " label=" << std::quoted(m.m_message)
        << " data=" << std::quoted(m.m_data) << '\n';
    }
  }
}
