#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <fstream>
#include <sstream>
#include <vector>
int main(int argc,char**argv){
 if(argc!=2)return 2;
 std::string root=argv[1];modsecurity::ModSecurity ms;modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<ms.whoAmI()<<"\n";
 int loaded=rules.loadFromUri((root+"/rules.conf").c_str());std::cout<<"LOAD "<<loaded<<"\n";
 if(loaded<0){std::cerr<<rules.getParserError();return 3;}
 std::ifstream in(root+"/inputs.tsv");std::string row;
 while(std::getline(in,row)){
  if(row.empty())continue;auto tab=row.find('\t');if(tab==std::string::npos)return 4;
  std::vector<std::pair<std::string,std::string>> h;auto fields=row.substr(tab+1);
  if(fields!="-"){std::istringstream s(fields);std::string f;while(std::getline(s,f,';')){auto eq=f.find('=');if(eq==std::string::npos)return 5;h.emplace_back(f.substr(0,eq),f.substr(eq+1));}}
  modsecurity::Transaction tx(&ms,&rules,nullptr);std::cout<<"CASE "<<row.substr(0,tab)<<"\n";
  std::cout<<"CONNECTION "<<tx.processConnection("127.0.0.1",1234,"127.0.0.1",80)<<"\n";
  std::cout<<"URI "<<tx.processURI("/fruit-conformance","GET","1.1")<<"\n";
  for(const auto&p:h)tx.addRequestHeader(p.first,p.second);
  std::cout<<"PHASE 1 "<<tx.processRequestHeaders()<<"\n";
  for(const auto&m:tx.m_rulesMessages)std::cout<<"MSG "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" | "<<m.m_data<<"\n";
 }
}
