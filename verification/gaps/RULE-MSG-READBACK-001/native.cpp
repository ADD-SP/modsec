#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
int main(int argc, char **argv) {
 if(argc!=2) return 2;
 modsecurity::ModSecurity engine;
 modsecurity::RulesSet rules;
 if(rules.loadFromUri(argv[1])<0) { std::cerr<<rules.getParserError()<<'\n'; return 3; }
 std::cout << "load=ok\n";
 for(const char *method : {"GET","POST","PUT","DELETE","GET"}) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
  tx.processURI("/fruit",method,"1.1");
  tx.processRequestHeaders();
  std::cout << "transaction=" << method << '\n';
  for(const auto &m:tx.m_rulesMessages) std::cout<<m.m_rule.m_ruleId<<'|'<<m.m_message<<'|'<<m.m_data<<'\n';
 }
}
