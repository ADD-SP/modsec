#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <stdexcept>
std::string read(const std::string& path) {
 std::ifstream f(path,std::ios::binary); if(!f) throw std::runtime_error(path);
 std::ostringstream s; s<<f.rdbuf(); return s.str();
}
void host(modsecurity::Transaction& tx,const char* stage,int rc){
 modsecurity::ModSecurityIntervention i{}; modsecurity::intervention::clean(&i);
 bool found=tx.intervention(&i);
 std::cout<<"HOST "<<stage<<" rc="<<rc<<" intervention="<<found<<" status="<<i.status<<" disruptive="<<i.disruptive<<" pause="<<i.pause<<" url="<<std::quoted(i.url?i.url:"")<<" log="<<std::quoted(i.log?i.log:"")<<"\n";
 modsecurity::intervention::free(&i);
}
int main(int argc,char** argv){
 if(argc!=3) return 2;
 modsecurity::ModSecurity m; modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<m.whoAmI()<<"\n";
 int rc=rules.loadFromUri(argv[1]); std::cout<<"LOAD "<<rc<<" "<<rules.getParserError()<<"\n"; if(rc<0)return 3;
 std::ifstream cases(std::string(argv[2])+"/cases.tsv"); std::string name,file;
 while(cases>>name>>file){
  auto body=read(std::string(argv[2])+"/"+file);
  std::cout<<"CASE "<<name<<" bytes="<<body.size()<<"\n";
  modsecurity::Transaction tx(&m,&rules,nullptr);
  host(tx,"uri",tx.processURI("/fruit?q=plum","POST","1.1"));
  host(tx,"content_type",tx.addRequestHeader("Content-Type","application/json"));
  host(tx,"content_length",tx.addRequestHeader("Content-Length",std::to_string(body.size())));
  host(tx,"headers",tx.processRequestHeaders());
  host(tx,"attach",tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size()));
  host(tx,"body",tx.processRequestBody());
  host(tx,"logging",tx.processLogging());
  for(const auto& msg:tx.m_rulesMessages)
   std::cout<<"MESSAGE "<<msg.m_rule.m_ruleId<<" "<<std::quoted(msg.m_message)<<" "<<std::quoted(msg.m_data)<<"\n";
  std::cout<<"END "<<name<<"\n";
 }
}
