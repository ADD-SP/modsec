#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
#include <vector>
#include <utility>
std::string hex(const std::string& s) { std::ostringstream o; for(unsigned char c:s) o<<std::hex<<std::setw(2)<<std::setfill('0')<<unsigned(c); return o.str(); }
void snap(const std::string& label, int phase, modsecurity::Transaction& tx) {
 modsecurity::ModSecurityIntervention it; modsecurity::intervention::clean(&it);
 bool active=tx.intervention(&it);
 std::cout<<"INTERVENTION\t"<<label<<'\t'<<phase<<'\t'<<active<<'\t'<<it.status<<'\t'<<it.disruptive<<'\n';
 modsecurity::intervention::free(&it);
 for(const auto& m:tx.m_rulesMessages) std::cout<<"MSG\t"<<label<<'\t'<<phase<<'\t'<<m.m_rule.m_ruleId<<'\t'<<hex(m.m_message)<<'\t'<<hex(m.m_data)<<'\n';
}
int main(int argc,char** argv) {
 if(argc!=3) return 2;
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 std::cout<<"VERSION\t"<<engine.whoAmI()<<'\n';
 auto load=rules.loadFromUri(argv[1]); std::cout<<"LOAD\t"<<load<<'\t'<<hex(rules.getParserError())<<'\n'; if(load<0)return 1;
 std::ifstream in(argv[2]); if(!in)return 3; std::string line;
 while(std::getline(in,line)) {
  std::istringstream row(line); std::string label,entry; std::getline(row,label,'\t');
  std::vector<std::pair<std::string,std::string>> headers;
  while(std::getline(row,entry,'\t')) {auto at=entry.find('=');headers.emplace_back(entry.substr(0,at),entry.substr(at+1));}
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout<<"RET\t"<<label<<"\tconnection\t"<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",8080)<<'\n';
  std::cout<<"RET\t"<<label<<"\turi\t"<<tx.processURI("/orchard","GET","1.1")<<'\n';
  for(auto& h:headers)tx.addRequestHeader(h.first,h.second);
  std::cout<<"RET\t"<<label<<"\t1\t"<<tx.processRequestHeaders()<<'\n'; snap(label,1,tx);
  for(auto& h:headers)tx.addResponseHeader(h.first,h.second);
  std::cout<<"RET\t"<<label<<"\t3\t"<<tx.processResponseHeaders(200,"HTTP/1.1")<<'\n';snap(label,3,tx);
 }
}
