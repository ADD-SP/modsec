#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <cstdlib>
int main(int argc,char**argv) {
 if(argc!=2) return 2;
 std::ifstream f(argv[1],std::ios::binary);
 if(!f) return 3;
 std::string input((std::istreambuf_iterator<char>(f)),{});
 modsecurity::ModSecurity ms;
 modsecurity::RulesSet rules;
 int load=rules.load(input.c_str());
 std::cout<<"VERSION="<<ms.whoAmI()<<"\nBYTES="<<input.size()<<" LOAD="<<load<<" ERROR="<<rules.getParserError()<<"\n";
 if(load<0) return 4;
 const char* methods[]={"GET","POST","PUT","HEAD","DELETE"};
 const char* uris[]={"/fruit","/fruit","/fruit","/typed","/negative-control"};
 for(int n=0;n<5;n++){
   modsecurity::Transaction tx(&ms,&rules,nullptr);
   int conn=tx.processConnection("127.0.0.1",1234,"127.0.0.1",80);
   int uri=tx.processURI(uris[n],methods[n],"1.1");
   int hdr=tx.processRequestHeaders();
   int body=tx.processRequestBody();
   modsecurity::ModSecurityIntervention it{};
   bool intervention=tx.intervention(&it);
   std::cout<<"method="<<methods[n]<<" uri="<<uris[n]<<" connection="<<conn<<" uri_rc="<<uri<<" headers="<<hdr<<" body="<<body<<" intervention="<<intervention<<" status="<<it.status<<" messages=";
   for(const auto& m:tx.m_rulesMessages) std::cout<<m.m_rule.m_ruleId<<":"<<m.m_message<<":"<<m.m_data<<"|";
   std::cout<<"\n";
   free(it.url); free(it.log);
 }
}
