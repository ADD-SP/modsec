#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
int main(int argc, char **argv) {
 if (argc != 5) return 2;
 modsecurity::ModSecurity engine;
 engine.setServerLogCb([](void*, const void*) {});
 modsecurity::RulesSet rules;
 std::ifstream input(argv[1]);
 std::string source((std::istreambuf_iterator<char>(input)), {});
 int loaded = rules.load(source.c_str());
 std::cout << "version=" << engine.whoAmI() << "\nload=" << loaded << "\n";
 if (loaded < 0) { std::cout << rules.getParserError() << "\n"; return 0; }
 for (int i=0;i<2;++i) {
  modsecurity::Transaction tx(&engine, &rules, nullptr);
  tx.processURI(i == 0 ? argv[2] : "/garden", "POST", "1.1");
  tx.addRequestHeader("Content-Type", i == 0 ? argv[3] : "application/x-www-form-urlencoded");
  std::string body = i == 0 ? argv[4] : "";
  tx.addRequestHeader("Content-Length", std::to_string(body.size()));
  std::cout << "headers=" << tx.processRequestHeaders() << "\n";
  tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()), body.size());
  std::cout << "body=" << tx.processRequestBody() << "\n";
  for (auto &m : tx.m_rulesMessages) std::cout << "event=" << m.m_rule.m_ruleId << ":" << m.m_message << "\n";
 }
}
