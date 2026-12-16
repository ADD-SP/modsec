#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <string>
struct Context { int tx; int phase; };
void host(void *p, const void *v) {
 auto &c=*static_cast<Context*>(p); auto &m=*static_cast<const modsecurity::RuleMessage*>(v);
 std::cout << "HOST tx="<<c.tx<<" call="<<c.phase<<" rule="<<m.m_rule.m_ruleId<<" msg="<<m.m_message<<" data="<<m.m_data<<"\n";
}
int main(int argc,char **argv) {
 if(argc!=3) return 2;
 modsecurity::ModSecurity engine; std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 engine.setServerLogCb(host,modsecurity::RuleMessageLogProperty);
 modsecurity::RulesSet rules; int loaded=rules.loadFromUri(argv[1]);
 std::cout<<"LOAD "<<loaded<<"\n"; if(loaded<0) return 3;
 for(int i=1;i<=3;i++) {
  Context c{i,0}; std::string id="fruit-tx"+std::to_string(i);
  modsecurity::Transaction tx(&engine,&rules,id.c_str(),&c);
  const char *uri=i==2?"/x?fruit=pear":"/x?fruit=apple"; const char *method=i==2?"GET":"POST";
  std::cout<<"URI tx="<<i<<" result="<<tx.processURI(uri,method,"1.1")<<"\n";
  c.phase=1; std::cout<<"CALL tx="<<i<<" phase=1 result="<<tx.processRequestHeaders()<<"\n";
  c.phase=2; int r=tx.processRequestBody(); std::cout<<"CALL tx="<<i<<" phase=2 result="<<r<<" retained="<<tx.m_rulesMessages.size()<<"\n";
  for(const auto &m: tx.m_rulesMessages) std::cout<<"RETAIN tx="<<i<<" rule="<<m.m_rule.m_ruleId<<" msg="<<m.m_message<<" data="<<m.m_data<<"\n";
 }
}
