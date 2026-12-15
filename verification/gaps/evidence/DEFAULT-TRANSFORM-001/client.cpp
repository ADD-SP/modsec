#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <iostream>
#include <iomanip>
int main(int argc, char**argv) {
 if(argc!=3) return 2;
 modsecurity::ModSecurity engine;
 std::cout << "VERSION " << engine.whoAmI() << '\n';
 modsecurity::RulesSet rules;
 int load=rules.loadFromUri(argv[1]);
 std::cout<<"CONFIG "<<argv[1]<<" INPUT "<<std::quoted(argv[2])<<" LOAD "<<load<<" ERROR "<<std::quoted(rules.getParserError())<<'\n';
 if(load<0) return 1;
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 std::cout<<"CONNECTION "<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<'\n';
 std::cout<<"URI "<<tx.processURI("/fruit","GET","1.1")<<'\n';
 tx.addRequestHeader("Host","fruit.invalid");
 tx.addRequestHeader("X-Fruit",argv[2]);
 std::cout<<"HEADERS "<<tx.processRequestHeaders()<<'\n';
 for(const auto &m:tx.m_rulesMessages) std::cout<<"MESSAGE ID "<<m.m_rule.m_ruleId<<" MSG "<<std::quoted(m.m_message)<<" DATA "<<std::quoted(m.m_data)<<'\n';
 std::cout<<"MESSAGE_COUNT "<<tx.m_rulesMessages.size()<<'\n';
}
