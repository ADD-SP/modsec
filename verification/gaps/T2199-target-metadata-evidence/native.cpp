#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"
#include "modsecurity/rule_message.h"
int main(int argc,char**argv){
 if(argc==2){modsecurity::ModSecurity e;std::cout<<e.whoAmI()<<"\n";return 0;}
 if(argc!=3)return 2;
 modsecurity::ModSecurity engine;modsecurity::RulesSet rules;
 std::ifstream input(argv[1]);std::string src((std::istreambuf_iterator<char>(input)),{});
 int loaded=rules.load(src.c_str());
 std::cout<<"LOAD\t"<<loaded<<"\t"<<rules.getParserError()<<"\n";
 if(loaded<0)return 0;
 std::ifstream txs(argv[2]);std::string line;
 while(std::getline(txs,line)){
  auto sep=line.find('\t');auto name=line.substr(0,sep),uri=line.substr(sep+1);
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  int u=tx.processURI(uri.c_str(),"GET","HTTP/1.1");
  int h=tx.processRequestHeaders();int b=tx.processRequestBody();
  std::cout<<"TX\t"<<name<<"\t"<<u<<"\t"<<h<<"\t"<<b<<"\t"<<tx.m_rulesMessages.size()<<"\n";
  for(const auto&m:tx.m_rulesMessages){std::cout<<"MSG\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\t";bool first=true;for(auto&t:m.m_tags){if(!first)std::cout<<"|";std::cout<<t;first=false;}std::cout<<"\n";}
 }
}
