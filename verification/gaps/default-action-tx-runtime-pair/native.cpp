#include <modsecurity/rule_message.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
using namespace modsecurity;
int main(int argc, char** argv) {
 if (argc != 2) return 2;
 ModSecurity engine; RulesSet rules;
 int loaded = rules.loadFromUri(argv[1]);
 std::cout << "load=" << loaded << " error=" << rules.getParserError() << '\n';
 if (loaded < 0) return 3;
 for (const char* method : {"POST", "GET"}) {
  Transaction tx(&engine, &rules, nullptr);
  tx.processConnection("127.0.0.1",1234,"127.0.0.1",80);
  tx.processURI("/synthetic", method, "1.1");
  tx.addRequestHeader("Host", "localhost");
  int phase=tx.processRequestHeaders();
  std::cout << "method=" << method << " headers=" << phase << '\n';
  for (const auto& m : tx.m_rulesMessages) std::cout << "message=" << m.m_rule.m_ruleId << ':' << m.m_message << '\n';
 }
}
