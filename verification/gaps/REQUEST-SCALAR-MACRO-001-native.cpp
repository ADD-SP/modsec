#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
int main() {
 modsecurity::ModSecurity engine;
 for (const char *which : {"uri", "line"}) {
  modsecurity::RulesSet rules;
  std::string src = "SecRuleEngine On\n";
  if (std::string(which) == "uri") src += R"(SecRule REQUEST_URI "@streq /fruit?ripe=1" "id:1601,phase:1,pass,nolog,setvar:tx:assigned=%{REQUEST_URI}"
SecRule TX:assigned "@streq /fruit?ripe=1" "id:1602,phase:1,deny,status:403"
)";
  else src += R"(SecRule REQUEST_LINE "@streq GET /fruit?ripe=1 HTTP/1.1" "id:1603,phase:1,pass,nolog,setvar:tx:assigned=%{REQUEST_LINE}"
SecRule TX:assigned "@streq GET /fruit?ripe=1 HTTP/1.1" "id:1604,phase:1,deny,status:418"
)";
  int loaded=rules.load(src.c_str(), "native-request-line-compare");
  if (loaded < 0) { std::cout<<which<<" load="<<loaded<<" error="<<rules.getParserError()<<"\n"; return 1; }
  for (const char *target : {"/fruit?ripe=1", "/fruit"}) {
   modsecurity::Transaction tx(&engine,&rules,nullptr);
   tx.processConnection("127.0.0.1",1234,"127.0.0.1",80);
   tx.processURI(target,"GET","1.1");
   int rc=tx.processRequestHeaders(); modsecurity::ModSecurityIntervention in{};
   bool hit=tx.intervention(&in);
   std::cout<<which<<" target="<<target<<" loaded="<<loaded<<" headers="<<rc<<" intervention="<<hit<<" status="<<(hit?in.status:0)<<"\n";
  }
 }
}
