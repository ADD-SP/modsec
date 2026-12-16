#include <iostream>
#include <iomanip>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/collection/collection.h>
static void snap(const char* file,int seq,const char* method,const char* phase,int rc,modsecurity::Transaction& tx) {
 std::cout<<"PHASE\t"<<file<<'\t'<<seq<<'\t'<<method<<'\t'<<phase<<'\t'<<rc;
 for(const char* key:{"fruit","seen"}) {auto v=tx.m_collections.m_tx_collection->resolveFirst(key); std::cout<<'\t'<<key<<'='<<std::quoted(v?*v:"<absent>");} std::cout<<'\n';
 int n=0;for(const auto& m:tx.m_rulesMessages) std::cout<<"MESSAGE\t"<<file<<'\t'<<seq<<'\t'<<phase<<'\t'<<n++<<'\t'<<m.m_rule.m_ruleId<<'\t'<<m.getPhase()<<'\t'<<std::quoted(m.m_message)<<'\t'<<std::quoted(m.m_data)<<'\n';
}
int main(int argc,char**argv) {
 modsecurity::ModSecurity ms;
 std::cout<<"VERSION\t"<<ms.whoAmI()<<'\n';
 for(int i=1;i<argc;i++) {
  modsecurity::RulesSet rules; int loaded=rules.loadFromUri(argv[i]);
  std::cout<<"LOAD\t"<<argv[i]<<'\t'<<loaded<<'\t'<<std::quoted(rules.getParserError())<<'\n';if(loaded<0) continue;
  int seq=0;for(const char* method:{"PUT","PATCH","PUT"}) {
   modsecurity::Transaction tx(&ms,&rules,nullptr);++seq;
   snap(argv[i],seq,method,"initial",0,tx);
   snap(argv[i],seq,method,"connection",tx.processConnection("127.0.0.1",12345,"127.0.0.1",80),tx);
   snap(argv[i],seq,method,"uri",tx.processURI("/fruit/jabuticaba",method,"1.1"),tx);
   tx.addRequestHeader("Host","fruit.invalid");
   tx.addRequestHeader("X-Fruit","Loquat");
   snap(argv[i],seq,method,"request_headers",tx.processRequestHeaders(),tx);
   snap(argv[i],seq,method,"request_body",tx.processRequestBody(),tx);
   tx.addResponseHeader("Content-Type","text/plain");
   snap(argv[i],seq,method,"response_headers",tx.processResponseHeaders(200,"HTTP/1.1"),tx);
   snap(argv[i],seq,method,"response_body",tx.processResponseBody(),tx);
   snap(argv[i],seq,method,"logging",tx.processLogging(),tx);
  }
 }
}
