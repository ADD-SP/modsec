#include <iostream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
int main(int argc, char **argv) {
 if(argc != 2) return 2;
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]); std::cout<<"version="<<engine.whoAmI()<<" load="<<loaded<<" error="<<rules.getParserError()<<"\n";
 if(loaded<0) return 0;
 for(int i=0;i<2;i++){ modsecurity::Transaction tx(&engine,&rules,nullptr); tx.processURI("/fruit?apple=red&pear=green","GET","HTTP/1.1"); tx.processRequestHeaders();
 std::cout<<"fresh="<<i<<" messages="<<tx.m_rulesMessages.size(); for(auto &m:tx.m_rulesMessages) std::cout<<" id="<<m.m_rule.m_ruleId; std::cout<<"\n"; }
}
