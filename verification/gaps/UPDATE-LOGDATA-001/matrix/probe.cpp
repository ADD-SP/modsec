#include <iostream>
#include <iomanip>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
int main(int argc, char **argv) {
 if (argc != 2) return 2;
 modsecurity::ModSecurity engine;
 modsecurity::RulesSet rules;
 std::cout << "version=" << engine.whoAmI() << "\nfixture=" << argv[1] << "\n";
 int loaded = rules.loadFromUri(argv[1]);
 std::cout << "load=" << loaded << " error=" << std::quoted(rules.getParserError()) << '\n';
 if (loaded < 0) return 1;
 for (const char *method : {"GET", "POST", "PUT", "GET"}) {
  modsecurity::Transaction tx(&engine, &rules, nullptr);
  int connection = tx.processConnection("127.0.0.1",1234,"127.0.0.1",80);
  int uri = tx.processURI("/fruit", method, "1.1");
  tx.addRequestHeader("Host", "fruit.invalid");
  int headers = tx.processRequestHeaders();
  std::cout << "transaction method=" << method << " connection=" << connection << " uri=" << uri << " headers=" << headers << " messages=" << tx.m_rulesMessages.size() << '\n';
  for (const auto &msg : tx.m_rulesMessages)
   std::cout << "id=" << msg.m_rule.m_ruleId << " message=" << std::quoted(msg.m_message) << " data=" << std::quoted(msg.m_data) << '\n';
 }
}
