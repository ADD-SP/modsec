#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <string>
void cb(void *, const void *p) {
 const auto &m=*static_cast<const modsecurity::RuleMessage*>(p);
 std::cout<<"MSG\t"<<m.m_message<<"\t"<<m.m_data<<"\n";
}
int main(int argc,char**argv) {
 if(argc!=2)return 2;
 modsecurity::ModSecurity ms;
 std::cout<<"VERSION\t"<<ms.whoAmI()<<"\n";
 ms.setServerLogCb(cb,modsecurity::RuleMessageLogProperty);
 std::ifstream cases(std::string(argv[1])+"/cases.txt");std::string name;
 while(std::getline(cases,name)) {
  std::cout<<"CASE\t"<<name<<"\n";
  modsecurity::RulesSet rules;
  int load=rules.loadFromUri((std::string(argv[1])+"/fixtures/"+name+".conf").c_str());
  std::cout<<"LOAD\t"<<load<<"\n";
  if(load<0){std::cout<<"ERROR\t"<<rules.getParserError()<<"\n";continue;}
  for(int i=0;i<2;i++) {
   std::cout<<"TX\t"<<i<<"\n";
   modsecurity::Transaction tx(&ms,&rules,nullptr);
   int c=tx.processConnection("127.0.0.1",12000,"127.0.0.1",80);
   int u=tx.processURI("/fruit","GET","1.1");
   int h=tx.processRequestHeaders();
   int b=tx.processRequestBody();
   std::cout<<"RETURN\t"<<c<<"\t"<<u<<"\t"<<h<<"\t"<<b<<"\n";
  }
 }
}
