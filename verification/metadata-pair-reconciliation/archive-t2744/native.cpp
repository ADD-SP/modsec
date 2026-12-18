#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
static void log_message(void*, const void *m){auto*r=static_cast<const modsecurity::RuleMessage*>(m); if(r) std::cout<<"message id="<<r->m_rule.m_ruleId<<" text="<<r->m_message<<" accuracy="<<r->m_rule.m_accuracy<<" maturity="<<r->m_rule.m_maturity<<" severity="<<r->m_severity<<" data="<<r->m_data<<"\n";}
int main(int argc,char**argv){std::ifstream f(argv[1]);std::string s((std::istreambuf_iterator<char>(f)),{});modsecurity::ModSecurity e;e.setServerLogCb(log_message, modsecurity::RuleMessageLogProperty);modsecurity::RulesSet r;int x=r.load(s.c_str(),"pair");std::cout<<"load="<<x<<"\n";if(x<0){std::cout<<r.getParserError()<<"\n";return 0;}modsecurity::Transaction t(&e,&r,nullptr);t.processURI("/x","GET","1.1");int h=t.processRequestHeaders();modsecurity::ModSecurityIntervention i{};int hit=t.intervention(&i);std::cout<<"headers="<<h<<" intervention="<<hit<<" status="<<i.status<<"\n";free(i.url);free(i.log);}
