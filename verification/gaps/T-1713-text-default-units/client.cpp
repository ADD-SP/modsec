#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
#include <string>
#include <vector>
std::string read(const std::string& p) { std::ifstream f(p); if (!f) throw std::runtime_error("cannot read "+p); std::ostringstream s; s<<f.rdbuf(); return s.str(); }
void callback(void *data, const void *entry) {
  const auto* m=static_cast<const modsecurity::RuleMessage*>(entry);
  auto* events=static_cast<std::vector<long long>*>(data);
  events->push_back(m->m_rule.m_ruleId);
  std::cout<<"HOST id="<<m->m_rule.m_ruleId<<" msg="<<std::quoted(m->m_message)<<" data="<<std::quoted(m->m_data)<<"\n";
}
int main(int argc,char**argv) {
 try {
  if(argc<4) throw std::runtime_error("client ORIGIN_MODE INPUT_MODE FILE...; origin=shared|path; input=hit|miss");
  modsecurity::ModSecurity engine;
  engine.setServerLogCb(callback,modsecurity::RuleMessageLogProperty);
  std::cout<<"NATIVE "<<engine.whoAmI()<<"\n";
  modsecurity::RulesSet rules; bool accepted=true;
  for(int i=3;i<argc;i++) {
   auto bytes=read(argv[i]); std::string origin=std::string(argv[1])=="shared"?"fruit-unit.conf":argv[i];
   int n=rules.load(bytes.c_str(),origin);
   std::cout<<"LOAD path="<<argv[i]<<" origin="<<origin<<" bytes="<<bytes.size()<<" result="<<n<<" error="<<std::quoted(rules.getParserError())<<"\n";
   if(n<0) {accepted=false;break;}
  }
  if(!accepted) return 0;
  for(int repeat=0;repeat<3;repeat++) {
   bool hit=std::string(argv[2])=="hit" && repeat!=1;
   const char* uri=hit?"/fruit?fruit=%20PEAR%20":"/fruit?fruit=PLUM";
   const char* method=hit?"PEAR":"PLUM";
   std::vector<long long> events;
   modsecurity::Transaction tx(&engine,&rules,&events);
   std::cout<<"TX "<<repeat<<" uri="<<uri<<" method="<<method<<" version=1.1\n";
   std::cout<<"CONNECTION "<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
   std::cout<<"URI "<<tx.processURI(uri,method,"1.1")<<"\n";
   int result=tx.processRequestHeaders();
   std::cout<<"HEADERS "<<result<<" retained="<<tx.m_rulesMessages.size()<<" host="<<events.size()<<"\n";
   for(const auto& m:tx.m_rulesMessages)
    std::cout<<"RETAINED id="<<m.m_rule.m_ruleId<<" msg="<<std::quoted(m.m_message)<<" data="<<std::quoted(m.m_data)<<"\n";
  }
 }catch(const std::exception& e){std::cerr<<e.what()<<"\n";return 2;}
}
