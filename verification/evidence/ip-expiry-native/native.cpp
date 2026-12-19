#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
static void cb(void*, const void* p) { const auto &m=*static_cast<const modsecurity::RuleMessage*>(p); std::cout<<"CALL\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\t"; for(auto &t:m.m_tags)std::cout<<t<<","; std::cout<<"\n"; }
int main(int argc,char**argv){modsecurity::ModSecurity e; std::cout<<"VERSION\t"<<e.whoAmI()<<"\n";e.setServerLogCb(cb,modsecurity::RuleMessageLogProperty);modsecurity::RulesSet r;int x=r.loadFromUri(argv[1]);std::cout<<"LOAD\t"<<x<<"\n";if(x<0){std::cout<<r.getParserError();return 1;}modsecurity::Transaction t(&e,&r,nullptr);t.processConnection("127.0.0.1",12345,"127.0.0.1",80);t.processURI("/","GET","1.1");t.processRequestHeaders();for(auto &m:t.m_rulesMessages)std::cout<<"KEEP\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\n";}
