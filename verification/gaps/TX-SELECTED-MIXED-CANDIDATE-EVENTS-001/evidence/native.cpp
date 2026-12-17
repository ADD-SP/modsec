#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iterator>
int main(int argc, char **argv) {
  if (argc < 3) return 2;
  std::ifstream input(argv[1], std::ios::binary);
  if (!input) return 3;
  std::ostringstream bytes; bytes << input.rdbuf();
  const std::string source = bytes.str();
  modsecurity::ModSecurity engine;
  modsecurity::RulesSet rules;
  std::cout << "VERSION " << engine.whoAmI() << "\n";
  const int loaded = rules.load(source.c_str(), argv[1]);
  std::cout << "LOAD " << loaded << " bytes=" << source.size() << " error=" << rules.getParserError() << "\n";
  if (loaded < 0) return 4;
  for (int i=2; i<argc; ++i) {
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    const int c=tx.processConnection("127.0.0.1",15321,"127.0.0.1",8080);
    const int u=tx.processURI("/local-fruit",argv[i],"1.1");
    const int h=tx.processRequestHeaders();
    std::cout << "PHASE " << i-2 << " connection=" << c << " uri=" << u << " request_headers=" << h << "\n";
    for (const auto &m:tx.m_rulesMessages) {
      std::cout << "RAW " << i-2 << " " << m.log() << "\n";
      std::cout << "OBS " << i-2 << " " << m.m_rule.m_ruleId << " " << m.m_message << " " << m.m_data << "\n";
    }
    const auto earlier = tx.m_rulesMessages.size();
    const int r=tx.processRequestBody();
    std::cout << "PHASE " << i-2 << " request_body=" << r << "\n";
    auto m=tx.m_rulesMessages.begin();
    std::advance(m, earlier);
    for (; m!=tx.m_rulesMessages.end(); ++m) {
      std::cout << "RAW " << i-2 << " " << m->log() << "\n";
      std::cout << "OBS " << i-2 << " " << m->m_rule.m_ruleId << " " << m->m_message << " " << m->m_data << "\n";
    }
  }
}
