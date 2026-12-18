#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <fstream>
#include <sstream>
void logcb(void *,const void *v){auto &m=*static_cast<const modsecurity::RuleMessage*>(v);std::cout<<"CALL|"<<m.m_rule.m_ruleId<<"|"<<m.m_message<<"|"<<m.m_data<<"\n";}
int main(int argc,char **argv){modsecurity::ModSecurity e;std::cerr<<e.whoAmI()<<"\n";e.setServerLogCb(logcb,modsecurity::RuleMessageLogProperty);modsecurity::RulesSet rules;std::ifstream f(argv[1]);std::stringstream s;s<<f.rdbuf();if(rules.load(s.str().c_str())<0){std::cout<<"LOAD|ERR|"<<rules.getParserError()<<"\n";return 0;}std::cout<<"LOAD|OK\n";for(int i=2;i<argc;i++){std::cout<<"TX|"<<i-2<<"|"<<argv[i]<<"\n";modsecurity::Transaction t(&e,&rules,nullptr);t.processConnection("127.0.0.1",12121,"127.0.0.1",80);bool form=std::getenv("FORM");t.processURI(form?"/f":argv[i],form?"POST":"GET","1.1");if(form)t.addRequestHeader("Content-Type","application/x-www-form-urlencoded");int p1=t.processRequestHeaders();std::cout<<"P1RET|"<<p1<<"\n";if(form){std::string u=argv[i];auto q=u.find('?');std::string b=q==std::string::npos?"":u.substr(q+1);t.appendRequestBody(reinterpret_cast<const unsigned char*>(b.data()),b.size());}int p2=t.processRequestBody();std::cout<<"P2RET|"<<p2<<"\n";modsecurity::ModSecurityIntervention it{};bool hit=t.intervention(&it);std::cout<<"INTERVENTION|"<<hit<<"|"<<it.status<<"|"<<it.disruptive<<"\n";for(auto &m:t.m_rulesMessages){std::cout<<"KEEP|"<<m.getPhase()<<"|"<<m.m_rule.m_ruleId<<"|"<<m.m_message<<"|"<<m.m_data<<"\n";std::cout<<"META|"<<m.getPhase()<<"|"<<m.m_rule.m_ruleId<<"|"<<m.m_severity<<"|";for(auto &tag:m.m_tags)std::cout<<tag<<",";std::cout<<"\n";std::cout<<"REASON|"<<m.m_match<<"|"<<m.m_reference<<"\n";if(&m.m_transaction!=&t)return 5;}for(auto k:{"0","1","2","count","last","walk","snap"}){auto v=t.m_collections.m_tx_collection->resolveFirst(k);std::cout<<"TXREAD|"<<k<<"|"<<(v?*v:"")<<"\n";}std::cout<<"IDENTITY|OWNED\n";}}
