#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <modsecurity/rule_message.h>
#include <modsecurity/collection/collection.h>
static void discard(void*, const void*){}
int main(int argc,char**argv){modsecurity::ModSecurity e; std::cout<<e.whoAmI()<<"\n";e.setServerLogCb(discard);modsecurity::RulesSet r;if(r.loadFromUri(argv[1])<0)return 3;modsecurity::Transaction t(&e,&r,nullptr);t.processURI("/","GET","1.1");t.processRequestHeaders(); for(auto&m:t.m_rulesMessages)std::cout<<m.m_rule.m_ruleId<<"|"<<m.m_data<<"|"<<m.m_message<<"\n";auto x=t.m_collections.m_tx_collection->resolveFirst("1");std::cout<<"TX1="<<(x?*x:"ABSENT")<<"\n";}
