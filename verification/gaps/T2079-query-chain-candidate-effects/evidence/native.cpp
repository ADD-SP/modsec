#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <memory>
#include <sstream>
int main(int argc,char**argv) {
 if(argc!=2) return 2;
 std::string root=argv[1],line,current;
 modsecurity::ModSecurity engine;
 std::cerr<<"VERSION\t"<<engine.whoAmI()<<"\n";
 std::unique_ptr<modsecurity::RulesSet> rules;
 std::ifstream inputs(root+"/inputs.tsv");
 while(std::getline(inputs,line)) {
  std::istringstream row(line); std::string name,index,uri;
  std::getline(row,name,'\t'); std::getline(row,index,'\t'); std::getline(row,uri);
  if(current!=name) { rules=std::make_unique<modsecurity::RulesSet>(); int loaded=rules->loadFromUri((root+"/fixtures/"+name+".conf").c_str());
   std::cout<<"LOAD\t"<<name<<"\t"<<loaded<<"\n"; if(loaded<0){std::cerr<<rules->getParserError();return 3;} current=name; }
  modsecurity::Transaction tx(&engine,rules.get(),nullptr);
  std::cout<<"TX\t"<<name<<"\t"<<index<<"\t"<<uri<<"\n";
  std::cout<<"RETURN\tconnection\t"<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
  std::cout<<"RETURN\turi\t"<<tx.processURI(uri.c_str(),"GET","1.1")<<"\n";
  std::cout<<"RETURN\theaders\t"<<tx.processRequestHeaders()<<"\n";
  for(const auto&m:tx.m_rulesMessages)std::cout<<"HEADER_MSG\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\n";
  std::cout<<"RETURN\tbody\t"<<tx.processRequestBody()<<"\n";
  for(const auto&m:tx.m_rulesMessages)std::cout<<"RETAINED_MSG\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\n";
 }
}
