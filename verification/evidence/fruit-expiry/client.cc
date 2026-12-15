#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <chrono>
#include <thread>
#include <iostream>
#include <fstream>
#include <sstream>
#include <iomanip>
using Clock=std::chrono::steady_clock;
int main(int argc,char**argv) {
 if(argc!=2) return 2;
 std::ifstream in(argv[1]); std::stringstream contents; contents<<in.rdbuf();
 modsecurity::ModSecurity engine;
 std::cout << "VERSION " << engine.whoAmI() << "\n";
 modsecurity::RulesSet rules;
 int loaded=rules.load(contents.str().c_str(),argv[1]);
 std::cout<<"LOAD "<<loaded<<" ERROR "<<rules.getParserError()<<"\n";
 if(loaded<0)return 0;
 auto start=Clock::now();
 auto run=[&](const char*uri,const char*key) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  double before=std::chrono::duration<double>(Clock::now()-start).count();
  int u=tx.processURI(uri,"GET","1.1");
  int h=tx.addRequestHeader("X-Fruit",key);
  int p=tx.processRequestHeaders();
  std::cout<<std::fixed<<std::setprecision(6)<<"TX "<<uri<<" KEY "<<key<<" BEFORE "<<before
    <<" AFTER "<<std::chrono::duration<double>(Clock::now()-start).count()
    <<" RETURNS "<<u<<","<<h<<","<<p<<"\n";
  for(const auto&msg:tx.m_rulesMessages)std::cout<<"MESSAGE "<<msg.m_rule.m_ruleId<<" "<<msg.m_message<<" DATA "<<msg.m_data<<"\n";
 };
 run("/write","peach");
 run("/read","peach"); run("/read","plum");
 for(int ms:{100,900,2200,3300}) {
  std::this_thread::sleep_until(start+std::chrono::milliseconds(ms));
  run("/read","peach");
 }
}
