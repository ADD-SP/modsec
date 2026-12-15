#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>

int main() {
  modsecurity::ModSecurity engine;
  std::ofstream rules_file("/tmp/t978-cookie-logdata.conf");
  rules_file << "SecRuleEngine On\n"
                "SecRule REQUEST_METHOD \"@streq GET\" \"id:97801,phase:1,pass,log,msg:'probe',logdata:'value=%{REQUEST_COOKIES.orchard}'\"\n";
  rules_file.close();
  modsecurity::RulesSet rules;
  const int loaded = rules.loadFromUri("/tmp/t978-cookie-logdata.conf");
  std::cout << "load=" << loaded << '\n';
  if (loaded < 0) return 1;
  modsecurity::Transaction transaction(&engine, &rules, nullptr);
  transaction.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
  transaction.processURI("/", "GET", "1.1");
  transaction.addRequestHeader("Cookie", "orchard=peach");
  transaction.processRequestHeaders();
  for (const auto &message : transaction.m_rulesMessages) {
    std::cout << "id=" << message.m_rule.m_ruleId << " data=" << message.m_data << '\n';
  }
}
