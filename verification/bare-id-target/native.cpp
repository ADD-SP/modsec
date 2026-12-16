#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
int main(int argc, char **argv) {
 if(argc != 2) return 2;
 std::ifstream in(argv[1], std::ios::binary); std::ostringstream b; b << in.rdbuf();
 auto bytes=b.str(); modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 int loaded=rules.load(bytes.c_str()); std::cout<<"version="<<engine.whoAmI()<<" load="<<loaded<<" error="<<rules.getParserError()<<"\n";
 if(loaded<0) return 0;
 for(int i=0;i<2;i++){ modsecurity::Transaction tx(&engine,&rules,nullptr); tx.processURI("/fruit","GET","HTTP/1.1"); tx.processRequestHeaders();
 std::cout<<"fresh="<<i<<" messages="<<tx.m_rulesMessages.size(); for(auto &m:tx.m_rulesMessages) std::cout<<" id="<<m.m_rule.m_ruleId; std::cout<<"\n"; }
}
