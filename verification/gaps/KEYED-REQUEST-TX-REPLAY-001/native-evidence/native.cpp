#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
int main(int argc,char** argv) {
 if(argc!=3) return 2;
 modsecurity::ModSecurity engine;
 modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 std::cout << "VERSION\t" << engine.whoAmI() << "\nLOAD\t" << loaded << '\n';
 if(loaded<0) {std::cerr<<rules.m_parserError.str();return 3;}
 std::ifstream inputs(argv[2]); std::string line;
 while(std::getline(inputs,line)) {
  std::vector<std::string> fields; size_t from=0,pos;
  while((pos=line.find('\t',from))!=std::string::npos){fields.push_back(line.substr(from,pos-from));from=pos+1;}
  fields.push_back(line.substr(from)); if(fields.size()%2!=1) return 4;
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  int conn=tx.processConnection("127.0.0.1",12345,"127.0.0.1",8080);
  int uri=tx.processURI("/pear-crate","GET","1.1");
  for(size_t i=1;i+1<fields.size();i+=2) tx.addRequestHeader(fields[i],fields[i+1]);
  int headers=tx.processRequestHeaders();
  std::cout<<"PHASE\t"<<fields[0]<<'\t'<<conn<<'\t'<<uri<<'\t'<<headers<<'\n';
  for(const auto& m: tx.m_rulesMessages) std::cout<<"MESSAGE\t"<<fields[0]<<'\t'<<m.m_rule.m_ruleId<<'\t'<<m.m_message<<'\t'<<m.m_data<<'\n';
 }
}
