#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <sstream>
using namespace modsecurity;
struct Context {int tx=0; int phase=0;};
void print(const char *kind, const Context &c,const RuleMessage &m) {
 std::cout<<kind<<" tx="<<c.tx<<" callphase="<<c.phase<<" id="<<m.m_rule.m_ruleId
 <<" msg="<<std::quoted(m.m_message)<<" data="<<std::quoted(m.m_data)<<"\n";
}
void logcb(void *v,const void *data) {
 const auto &c=*static_cast<Context*>(v); const auto &m=*static_cast<const RuleMessage*>(data);
 print("HOST",c,m); std::cout<<"HOST_RENDERED "<<std::quoted(m.errorLog())<<"\n";
}
int main(int argc,char **argv) {
 if(argc!=3) return 2;
 ModSecurity engine; Context ctx;
 std::cout<<"RUNTIME "<<engine.whoAmI()<<"\n";
 engine.setServerLogCb(logcb,RuleMessageLogProperty);
 RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 std::cout<<"LOAD "<<loaded<<" ERROR "<<std::quoted(rules.getParserError())<<"\n";
 if(loaded<0) return 0;
 std::ifstream inputs(argv[2]); std::string line;
 while(std::getline(inputs,line)) {
  std::istringstream row(line); std::string method,uri,fruit;
  std::getline(row,method,'\t'); std::getline(row,uri,'\t'); std::getline(row,fruit);
  ctx.tx++; ctx.phase=0;
  Transaction tx(&engine,&rules,&ctx);
  std::cout<<"INPUT tx="<<ctx.tx<<" method="<<method<<" uri="<<uri<<" fruit="<<fruit<<"\n";
  std::cout<<"CONNECT "<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
  std::cout<<"URI "<<tx.processURI(uri.c_str(),method.c_str(),"1.1")<<"\n";
  tx.addRequestHeader(std::string("Host"),std::string("fruit.invalid"));
  tx.addRequestHeader(std::string("X-Fruit"),fruit);
  size_t saved=0;
  for(int phase=1;phase<=5;phase++) {
   ctx.phase=phase; int rc=0;
   if(phase==1) rc=tx.processRequestHeaders();
   if(phase==2) rc=tx.processRequestBody();
   if(phase==3) {tx.addResponseHeader(std::string("Content-Type"),std::string("text/plain")); rc=tx.processResponseHeaders(200,"HTTP/1.1");}
   if(phase==4) rc=tx.processResponseBody();
   if(phase==5) rc=tx.processLogging();
   std::cout<<"PHASE tx="<<ctx.tx<<" phase="<<phase<<" rc="<<rc<<" retained="<<tx.m_rulesMessages.size()<<"\n";
   size_t i=0; for(const auto &m:tx.m_rulesMessages) {if(i++>=saved) print("RETAINED",ctx,m);}
   saved=tx.m_rulesMessages.size();
  }
 }
}
