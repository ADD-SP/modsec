#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
static std::vector<std::string> callbacks;
static void logger(void*,const void* p) {
 const auto& m=*static_cast<const modsecurity::RuleMessage*>(p);
 callbacks.push_back(std::to_string(m.m_rule.m_ruleId)+" "+m.m_message+" "+(m.m_noAuditLog?"false":"true"));
}
int main(int argc,char**argv) {
 if(argc==2 && std::string(argv[1])=="--version") {modsecurity::ModSecurity m;std::cout<<m.whoAmI()<<"\n";return 0;}
 if(argc!=3)return 2;
 modsecurity::ModSecurity engine;
 engine.setServerLogCb(logger,modsecurity::RuleMessageLogProperty);
 modsecurity::RulesSet rules;
 if(rules.loadFromUri(argv[1])<0){std::cout<<"LOAD_ERROR "<<rules.getParserError()<<"\n";return 0;}
 std::cout<<"LOAD_OK\n";
 std::ifstream inputs(argv[2]);std::string line;int idx=0;
 while(std::getline(inputs,line)) {
  std::istringstream fields(line);std::string method,uri,version;
  std::getline(fields,method,'\t');std::getline(fields,uri,'\t');std::getline(fields,version);
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout<<"TX "<<idx++<<"\n";
  std::cout<<"URI_RETURN "<<tx.processURI(uri.c_str(),method.c_str(),version.c_str())<<"\n";
  for(int phase:{1,2,5}) {
   callbacks.clear();
   int result=phase==1?tx.processRequestHeaders():phase==2?tx.processRequestBody():tx.processLogging();
   std::cout<<"PHASE "<<phase<<" "<<result<<"\n";
   for(auto& c:callbacks)std::cout<<"CALLBACK "<<c<<"\n";
   for(const auto& m:tx.m_rulesMessages)std::cout<<"RETAIN "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" true true "<<(!m.m_noAuditLog?"true":"false")<<"\n";
   std::cout<<"MESSAGES "<<tx.m_rulesMessages.size()<<" AUDIT_SELECTION_UNAVAILABLE\n";
   std::string h=tx.toOldAuditLogFormat(modsecurity::audit_log::AuditLog::HAuditLogPart,"fruit-boundary","");
   std::cout<<"H_BEGIN\n"<<h<<"H_END\n";
  }
 }
}
