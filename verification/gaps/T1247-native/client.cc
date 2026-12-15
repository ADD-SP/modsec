#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <chrono>
#include <thread>
#include <iostream>
#include <iomanip>
#include <cstdlib>
using Wall=std::chrono::system_clock;
using Mono=std::chrono::steady_clock;
double wall() {return std::chrono::duration<double>(Wall::now().time_since_epoch()).count();}
int main(int argc,char**argv) {
 if(argc!=3) return 2;
 modsecurity::ModSecurity ms;
 modsecurity::RulesSet rules;
 std::cout<<std::fixed<<std::setprecision(6)<<"VERSION "<<ms.whoAmI()<<"\n";
 int loaded=rules.loadFromUri(argv[1]);
 std::cout<<"LOAD "<<loaded<<" "<<rules.getParserError()<<"\n";
 if(loaded<0) return 3;
 // Wait for a natural start fraction; neither clock is modified.
 double now=wall(),fraction=std::atof(argv[2]);
 double target=static_cast<long long>(now)+1+fraction;
 std::this_thread::sleep_for(std::chrono::duration<double>(target-now));
 auto origin=Mono::now();
 auto tx=[&](const char*uri) {
  double before=wall(); auto mono=Mono::now();
  modsecurity::Transaction t(&ms,&rules,nullptr);
  int a=t.processConnection("127.0.0.1",40000,"127.0.0.1",80);
  int b=t.processURI(uri,"GET","1.1");
  int c=t.processRequestHeaders();
  std::cout<<"TX uri="<<uri<<" elapsed_s="<<std::chrono::duration<double>(mono-origin).count()<<" wall_before="<<before<<" wall_after="<<wall()<<" connection="<<a<<" uri_ret="<<b<<" headers="<<c<<" messages="<<t.m_rulesMessages.size()<<"\n";
  for(const auto&m:t.m_rulesMessages) std::cout<<"MSG "<<m.m_rule.m_ruleId<<" | "<<m.m_message<<" | "<<m.m_data<<"\n";
  std::cout<<std::flush;
 };
 tx("/seed");
 for(double delay:{0.,1.8,2.1,2.5,3.1,4.3}) {
  std::this_thread::sleep_until(origin+std::chrono::duration_cast<Mono::duration>(std::chrono::duration<double>(delay)));
  tx("/read");
 }
}
