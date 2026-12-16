#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
void dump(const char* phase, modsecurity::Transaction& tx) {
  std::cout << "OBS " << phase << " total=" << tx.m_rulesMessages.size() << '\n';
  for (const auto& m : tx.m_rulesMessages) {
    std::cout << "MESSAGE id=" << m.m_rule.m_ruleId << " msg=" << std::quoted(m.m_message)
              << " data=" << std::quoted(m.m_data) << '\n';
  }
}
int main(int argc, char** argv) {
  if (argc != 2) return 2;
  modsecurity::ModSecurity engine;
  std::cout << "ENGINE " << engine.whoAmI() << '\n';
  modsecurity::RulesSet rules;
  int loaded=rules.loadFromUri(argv[1]);
  std::cout << "LOAD " << loaded << " error=" << rules.getParserError() << '\n';
  if (loaded < 0) return 3;
  for (const char* mode : {"absent", "ordinary", "fresh_absent"}) {
    std::cout << "CASE " << mode << " POST /fruit HTTP/1.1 response=201 HTTP/1.1\n";
    modsecurity::Transaction tx(&engine,&rules,nullptr);
    std::cout << "CONNECTION " << tx.processConnection("127.0.0.1",12345,"127.0.0.1",80) << '\n';
    std::cout << "URI " << tx.processURI("/fruit","POST","1.1") << '\n';
    tx.addRequestHeader("Host","fruit.invalid");
    std::cout << "REQUEST_HEADERS " << tx.processRequestHeaders() << '\n';
    dump("phase1",tx);
    std::cout << "REQUEST_BODY " << tx.processRequestBody() << '\n';
    if (std::string(mode)=="ordinary") std::cout << "ADD_TYPE " << tx.addResponseHeader("Content-Type","text/plain; charset=utf-8") << '\n';
    std::cout << "RESPONSE_HEADERS " << tx.processResponseHeaders(201,"HTTP/1.1") << '\n';
    dump("phase3",tx);
  }
}
