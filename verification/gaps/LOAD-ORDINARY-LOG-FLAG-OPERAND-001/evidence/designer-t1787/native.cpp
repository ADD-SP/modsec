#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
#include <string>
int main(int argc, char **argv) {
  modsecurity::ModSecurity ms;
  std::cout << "VERSION " << std::quoted(ms.whoAmI()) << '\n';
  for (int i=1; i<argc; ++i) {
    std::ifstream f(argv[i]); std::ostringstream buf; buf << f.rdbuf();
    if (!f) return 2;
    for (int mode=0; mode<2; ++mode) {
      modsecurity::RulesSet rules;
      int loaded = mode ? rules.loadFromUri(argv[i]) : rules.load(buf.str().c_str(), argv[i]);
      std::cout << "LOAD " << std::quoted(argv[i]) << " api=" << (mode ? "file" : "text") << " result=" << loaded << " error=" << std::quoted(rules.getParserError()) << '\n';
      if (loaded < 0) continue;
      modsecurity::Transaction tx(&ms, &rules, nullptr);
      int conn=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
      int uri=tx.processURI("/fruit", "GET", "1.1");
      int headers=tx.processRequestHeaders();
      std::cout << "TX conn=" << conn << " uri=" << uri << " headers=" << headers << " messages=" << tx.m_rulesMessages.size() << '\n';
      for (const auto &m : tx.m_rulesMessages) {
        std::cout << "MESSAGE id=" << m.m_rule.m_ruleId << " message=" << std::quoted(m.m_message) << " data=" << std::quoted(m.m_data) << '\n';
      }
    }
  }
}
