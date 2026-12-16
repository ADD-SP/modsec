#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
int main(int argc, char** argv) {
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 std::cout << "runtime=" << engine.whoAmI() << " load=" << rules.loadFromUri(argc > 1 ? argv[1] : "keyed_union.conf") << '\n';
 for (bool reverse : {false,true}) for (bool both : {true,false}) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  tx.processConnection("127.0.0.1",12345,"127.0.0.1",80); tx.processURI("/fruit","GET","1.1");
  const char* av = reverse && both ? "apple" : "apple";
  const char* bv = both ? "apple" : "pear";
  if (reverse) { tx.addRequestHeader("X-Fruit-B",bv); tx.addRequestHeader("X-Fruit-A",av); }
  else { tx.addRequestHeader("X-Fruit-A",av); tx.addRequestHeader("X-Fruit-B",bv); }
  tx.processRequestHeaders();
  std::cout << "reverse="<<reverse<<" both="<<both<<"\n";
  for (auto& m:tx.m_rulesMessages) std::cout<<m.m_rule.m_ruleId<<" "<<std::quoted(m.m_message)<<" "<<std::quoted(m.m_data)<<'\n';
 }
}
