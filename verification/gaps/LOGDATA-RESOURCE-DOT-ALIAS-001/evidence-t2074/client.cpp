#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
int main(int argc,char**argv) {
 modsecurity::ModSecurity engine;
 std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 modsecurity::RulesSet rules;
 int load=rules.loadFromUri(argv[1]); std::cout<<"LOAD "<<load<<" "<<rules.m_parserError.str()<<"\n";
 if(load<0)return 0;
 for(int n=0;n<3;n++) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout<<"TX "<<n<<"\n";
  std::cout<<"CONNECTION "<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",8080)<<"\n";
  std::cout<<"URI "<<tx.processURI("/orchard/check","GET","1.1")<<"\n";
  tx.addRequestHeader("X-Bucket",n==1?"fig":"quince");
  tx.addRequestHeader("X-Empty","");
  for(int p=1;p<=5;p++){
   int r=0;
   if(p==1)r=tx.processRequestHeaders();
   if(p==2)r=tx.processRequestBody();
   if(p==3)r=tx.processResponseHeaders(200,"HTTP/1.1");
   if(p==4)r=tx.processResponseBody();
   if(p==5)r=tx.processLogging();
   std::cout<<"PHASE "<<p<<" RETURN "<<r<<"\n";
   for(const auto&m:tx.m_rulesMessages){
    std::cout<<"MSG "<<m.m_rule.m_ruleId<<"|"<<m.m_message<<"|"<<m.m_data<<"|";
    bool first=true;for(auto&t:m.m_tags){if(!first)std::cout<<",";std::cout<<t;first=false;}
    std::cout<<"\n";
   }
  }
 }
}
