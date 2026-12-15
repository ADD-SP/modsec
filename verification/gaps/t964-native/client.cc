#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <iomanip>
int main(int argc, char **argv) {
 if (argc != 2) return 2;
 modsecurity::ModSecurity engine;
 std::cout << "VERSION " << engine.whoAmI() << '\n';
 modsecurity::RulesSet rules;
 std::ifstream in(argv[1]);
 if (!in) return 3;
 std::string config((std::istreambuf_iterator<char>(in)), {});
 int loaded=rules.load(config.c_str(), argv[1]);
 std::cout << "LOAD " << loaded << " ERROR " << std::quoted(rules.getParserError()) << '\n';
 if (loaded < 0) return 0;
 for (const auto *fruit : {"Apple", "apple", "APPLE", "Pear"}) {
  modsecurity::Transaction tx(&engine, &rules, nullptr);
  int conn=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
  int uri=tx.processURI("/fruit", "GET", "1.1");
  tx.addRequestHeader("Host", "fruit.local");
  tx.addRequestHeader("X-Fruit", fruit);
  int headers=tx.processRequestHeaders();
  std::cout << "INPUT " << fruit << " RETURNS " << conn << ',' << uri << ',' << headers << " MESSAGES " << tx.m_rulesMessages.size() << '\n';
  for (const auto &m : tx.m_rulesMessages)
   std::cout << "RULE " << m.m_rule.m_ruleId << " MSG " << std::quoted(m.m_message) << " DATA " << std::quoted(m.m_data) << '\n';
 }
}
