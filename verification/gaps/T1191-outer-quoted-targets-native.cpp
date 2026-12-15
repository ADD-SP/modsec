#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <iostream>
#include <filesystem>
#include <fstream>
#include <sstream>
int main(){std::ifstream f(std::filesystem::path(__FILE__).parent_path() / "T1191-outer-quoted-targets.rules");std::ostringstream b;b<<f.rdbuf();modsecurity::ModSecurity e;modsecurity::RulesSet r;int n=r.load(b.str().c_str());std::cout<<"load="<<n<<" error="<<r.getParserError()<<"\n";if(n<0)return 2;for(auto [m,u]:{std::pair{"POST","/fruit"}, {"GET","/fruit"}, {"POST","/other"}, {"GET","/other"}}){modsecurity::Transaction t(&e,&r,nullptr);t.processConnection("127.0.0.1",1234,"127.0.0.1",80);t.processURI(u,m,"1.1");int p=t.processRequestHeaders();std::cout<<m<<" "<<u<<" phase="<<p<<" messages="<<t.m_rulesMessages.size();for(auto &x:t.m_rulesMessages)std::cout<<" ["<<x.m_rule.m_ruleId<<":"<<x.m_message<<"]";std::cout<<"\n";}}
