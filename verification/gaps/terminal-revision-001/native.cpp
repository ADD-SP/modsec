#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <iomanip>
int main(int argc, char **argv) {
  modsecurity::ModSecurity engine;
  std::cout << engine.whoAmI() << '\n';
  for(int i=1;i<argc;++i) {
    std::ifstream file(argv[i], std::ios::binary);
    if (!file) { std::cerr << "cannot open fixture: " << argv[i] << '\n'; return 2; }
    std::string source((std::istreambuf_iterator<char>(file)), {});
    modsecurity::RulesSet rules;
    int loaded=rules.load(source.c_str(), "revision.conf");
    std::cout << argv[i] << " loaded=" << loaded << '\n';
    if(loaded < 0) { std::cout << rules.getParserError() << '\n'; continue; }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1", 1200, "127.0.0.1", 80);
    tx.processURI("/fruit", "GET", "1.1");
    std::cout << "headers=" << tx.processRequestHeaders() << '\n';
    for(const auto &message:tx.m_rulesMessages) {
      std::cout << "id=" << message.m_rule.m_ruleId << " rev=";
      for(unsigned char c:message.m_rule.m_rev) std::cout << std::hex << std::setfill('0') << std::setw(2) << unsigned(c);
      std::cout << std::dec << '\n';
    }
  }
}
