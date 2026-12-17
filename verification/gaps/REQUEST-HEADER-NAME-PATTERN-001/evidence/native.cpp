#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
int main(int argc,char**argv){
 if(argc!=2)return 2;std::string root=argv[1];
 modsecurity::ModSecurity e;modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<e.whoAmI()<<"\n";
 int loaded=rules.loadFromUri((root+"/rules.conf").c_str());
 std::cout<<"LOAD "<<loaded<<"\n";if(loaded<0){std::cerr<<rules.m_parserError.str();return 2;}
 std::ifstream in(root+"/inputs.tsv");std::string line;
 while(std::getline(in,line)){
  auto split=line.find('\t');std::string fields=line.substr(split+1);
  modsecurity::Transaction tx(&e,&rules,nullptr);
  std::cout<<"CASE "<<line.substr(0,split)<<"\n";
  std::cout<<"PHASE connection "<<tx.processConnection("127.0.0.1",1234,"127.0.0.1",80)<<"\n";
  std::cout<<"URI "<<tx.processURI("/fruit-conformance","GET","1.1")<<"\n";
  if(fields!="-"){std::istringstream h(fields);std::string p;while(std::getline(h,p,';')){auto n=p.find('=');tx.addRequestHeader(p.substr(0,n),p.substr(n+1));}}
  std::cout<<"PHASE 1 "<<tx.processRequestHeaders()<<"\n";
  for(const auto&m:tx.m_rulesMessages)std::cout<<"MSG "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" | "<<m.m_data<<"\n";
 }
}
