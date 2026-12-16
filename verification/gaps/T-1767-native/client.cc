#include <modsecurity/modsecurity.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
static std::string context;
static void callback(void *, const void *p) {
 const auto &m=*static_cast<const modsecurity::RuleMessage*>(p);
 std::cout<<"CALLBACK|"<<context<<"|"<<m.m_rule.m_ruleId<<"|"<<m.m_message<<"|"<<m.m_data<<"\n";
}
int main(int argc,char**argv) {
 if(argc!=2) return 2;
 std::ifstream in(argv[1]); std::ostringstream b; b<<in.rdbuf();
 modsecurity::ModSecurity ms; ms.setServerLogCb(callback, modsecurity::RuleMessageLogProperty);
 std::cout<<"VERSION|"<<ms.whoAmI()<<"\n";
 modsecurity::RulesSet rules; int loaded=rules.load(b.str().c_str());
 std::cout<<"LOAD|"<<loaded<<"|"<<rules.getParserError()<<"\n"; if(loaded<0)return 3;
 for(std::string mode:{"pre","between","late","missing","empty","fresh","incremental","interleaved","single"}) {
  modsecurity::Transaction tx(&ms,&rules,nullptr);
  context=mode+"/setup";
  std::cout<<"RETURN|"<<context<<"|connection|"<<tx.processConnection("127.0.0.1",1234,"127.0.0.1",80)<<"\n";
  std::cout<<"RETURN|"<<context<<"|uri|"<<tx.processURI("/fruit","GET","1.1")<<"\n";
  auto attach=[&] {
   context=mode+"/attach";
   auto add=[&](const std::string&k,const std::string&v){int r=tx.addResponseHeader(k,v);std::cout<<"ADD|"<<mode<<"|"<<k<<"|"<<v<<"|"<<r<<"\n";};
   if(mode=="empty")add("X-Fruit","");
   else if(mode=="interleaved") {add("X-Fruit","apple");add("Content-Type","text/plain");add("X-Fruit","pear");}
   else {add("X-Fruit","apple");add("Content-Type","text/plain");add("X-Fruit","pear");}
  };
  auto phase=[&](int p){context=mode+"/p"+std::to_string(p);int r=p==1?tx.processRequestHeaders():p==2?tx.processRequestBody():tx.processResponseHeaders(200,"1.1");std::cout<<"RETURN|"<<context<<"|phase|"<<r<<"\n";};
  if(mode=="pre"||mode=="empty"||mode=="interleaved") { attach(); }
  if(mode=="incremental"||mode=="single") {int r=tx.addResponseHeader(std::string("X-Fruit"),std::string("apple"));std::cout<<"ADD|"<<mode<<"|X-Fruit|apple|"<<r<<"\n";}
  phase(1);
  if(mode=="between") { attach(); }
  if(mode=="incremental") {int a=tx.addResponseHeader(std::string("X-Fruit"),std::string("pear"));int b=tx.addResponseHeader(std::string("Content-Type"),std::string("text/plain"));std::cout<<"ADD|"<<mode<<"|X-Fruit|pear|"<<a<<"\nADD|"<<mode<<"|Content-Type|text/plain|"<<b<<"\n";}
  phase(2);
  if(mode=="late") { attach(); }
  phase(3);
  context=mode+"/retained";
  for(const auto&m:tx.m_rulesMessages)std::cout<<"RETAINED|"<<context<<"|"<<m.m_rule.m_ruleId<<"|"<<m.m_message<<"|"<<m.m_data<<"\n";
 }
}
