#include <modsecurity/rule_message.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
#include <sstream>
int main(int argc, char **argv) {
  if (argc != 3) return 2;
  std::ifstream f(argv[1]); std::ostringstream s; s << f.rdbuf();
  modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
  std::cout << "VERSION " << engine.whoAmI() << "\n";
  int load = rules.load(s.str().c_str(), argv[1]);
  std::cout << "LOAD " << (load >= 0) << "\n";
  if (load < 0) { std::cout << rules.getParserError(); return 0; }
  modsecurity::Transaction tx(&engine, &rules, nullptr);
  tx.processURI(argv[2], "GET", "1.1");
  std::cout << "PHASE " << tx.processRequestHeaders() << "\n";
  for (const auto &m : tx.m_rulesMessages)
    std::cout << "MSG " << m.m_message << "|" << m.m_data << "\n";
}
