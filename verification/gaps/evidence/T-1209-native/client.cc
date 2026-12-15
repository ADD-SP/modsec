#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <chrono>
#include <thread>
#include <iostream>
#include <memory>
#include <string>
int main(int argc, char**argv) {
 if(argc<2 || argc>3) return 2;
 modsecurity::ModSecurity ms;
 modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<ms.whoAmI()<<"\n";
 int loaded=rules.loadFromUri(argv[1]);
 std::cout<<"LOAD "<<loaded<<" "<<rules.getParserError()<<"\n";
 if(loaded<0) return 3;
 auto start=std::chrono::steady_clock::now();
 auto elapsed=[&]{return std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::steady_clock::now()-start).count();};
 auto tx=[&](const char* uri) {
  auto t=std::make_unique<modsecurity::Transaction>(&ms,&rules,nullptr);
  int a=t->processConnection("127.0.0.1",40000,"127.0.0.1",80);
  int b=t->processURI(uri,"GET","1.1");
  int c=t->processRequestHeaders();
  std::cout<<"TX "<<uri<<" elapsed_ms="<<elapsed()<<" connection="<<a<<" uri="<<b<<" headers="<<c<<"\n";
  return t;
 };
 auto dump=[&](modsecurity::Transaction& t, const char* label){
  std::cout<<"MESSAGES "<<label<<" elapsed_ms="<<elapsed()<<"\n";
  for(const auto& m:t.m_rulesMessages)
   std::cout<<m.m_rule.m_ruleId<<" | "<<m.m_message<<" | "<<m.m_data<<"\n";
 };
 {auto t=tx("/other-seed");dump(*t,"other-seed");}
 auto seed=tx("/seed");dump(*seed,"seed-immediate");
 std::cout<<"WAIT requested_ms=4200\n"<<std::flush;
 std::this_thread::sleep_for(std::chrono::milliseconds(4200));
 if(argc==3 && std::string(argv[2])=="fresh-first") {auto t=tx("/fresh");dump(*t,"fresh-before-seed-reread");}
 int body=seed->processRequestBody();
 std::cout<<"BODY ret="<<body<<" elapsed_ms="<<elapsed()<<"\n";
 dump(*seed,"seed-after-wait-cumulative");
 seed.reset();
 {auto t=tx("/fresh");dump(*t,"fresh-same-key");}
 {auto t=tx("/other");dump(*t,"fresh-distinct-key");}
}
