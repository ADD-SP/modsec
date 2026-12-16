#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
struct Context { int tx; int phase; };
void host(void *p, const void *v) {
 auto &c=*static_cast<Context*>(p); auto &m=*static_cast<const modsecurity::RuleMessage*>(v);
 std::cout << "HOST tx="<<c.tx<<" phase="<<c.phase<<" rule="<<m.m_rule.m_ruleId<<" msg="<<m.m_message<<"\n";
}
int main(int argc,char **argv) {
 if(argc!=4) return 2;
 modsecurity::ModSecurity engine; std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 engine.setServerLogCb(host,modsecurity::RuleMessageLogProperty);
 modsecurity::RulesSet rules; int loaded=rules.loadFromUri(argv[1]);
 std::cout<<"LOAD "<<loaded<<"\n"; if(loaded<0) {std::cout<<"ERROR "<<rules.getParserError()<<"\n"; return 3;}
 std::ifstream in(argv[2]); std::string line; int i=0;
 while(std::getline(in,line)) { ++i; Context c{i,0}; std::string id="fruit-tx"+std::to_string(i); modsecurity::Transaction tx(&engine,&rules,id.c_str(),&c);
  std::cout<<"TX "<<i<<" input="<<line<<"\n";
  std::cout<<"URI tx="<<i<<" result="<<tx.processURI("/fruit","GET","1.1")<<"\n";
  tx.addResponseHeader("Content-Type","text/plain");
  if(line!="absent") {tx.addResponseHeader("X-Fruit",line); tx.appendResponseBody(reinterpret_cast<const unsigned char*>(line.data()),line.size());}
  c.phase=1; int r=tx.processRequestHeaders(); std::cout<<"CALL tx="<<i<<" phase=1 result="<<r<<"\n";
  c.phase=2; r=tx.processRequestBody(); std::cout<<"CALL tx="<<i<<" phase=2 result="<<r<<"\n";
  for(int n=1;n<=(std::string(argv[3])=="repeat"?2:1);n++) {
   c.phase=3; r=tx.processResponseHeaders(200,"HTTP/1.1"); std::cout<<"CALL tx="<<i<<" phase=3 n="<<n<<" result="<<r<<" retained="<<tx.m_rulesMessages.size()<<"\n";
   c.phase=4; r=tx.processResponseBody(); std::cout<<"CALL tx="<<i<<" phase=4 n="<<n<<" result="<<r<<" retained="<<tx.m_rulesMessages.size()<<"\n";
  }
  for(const auto &m: tx.m_rulesMessages) std::cout<<"RETAIN tx="<<i<<" rule="<<m.m_rule.m_ruleId<<" msg="<<m.m_message<<"\n";
 }
}
