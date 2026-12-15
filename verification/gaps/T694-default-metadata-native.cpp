#include <modsecurity/rule_message.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <fstream>
int main(){modsecurity::ModSecurity ms; for(auto conf: {std::string("SecRuleEngine On\nSecDefaultAction \"phase:1,pass,msg:'default-apple',logdata:'default-pear',tag:'fruit:plum',tag:'fruit:plum'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:777,log\"\n"), std::string("SecRuleEngine On\nSecDefaultAction \"phase:1,pass,msg:'default-apple',logdata:'default-pear',tag:'fruit:plum'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:778,msg:'own-apple',logdata:'own-pear',tag:'own-plum'\"\n")}) {std::ofstream f("/tmp/test.conf");f<<conf;f.close();modsecurity::RulesSet rs;std::cout<<"load="<<rs.loadFromUri("/tmp/test.conf")<<"\n";modsecurity::Transaction tx(&ms,&rs,nullptr);tx.processURI("/","GET","1.1");tx.processRequestHeaders();for(auto&m:tx.m_rulesMessages){std::cout<<m.m_rule.m_ruleId<<" msg="<<m.m_message<<" data="<<m.m_data<<" tags=";for(auto&t:m.m_tags)std::cout<<"["<<t<<"]";std::cout<<"\n";}}}
