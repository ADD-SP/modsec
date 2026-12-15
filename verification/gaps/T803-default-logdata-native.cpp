#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
int main(){modsecurity::ModSecurity e; std::ofstream f("/tmp/logdata.conf"); f<<"SecRuleEngine On\nSecDefaultAction \"phase:1,pass,logdata:'default-pear'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:1,phase:1,pass,log,msg:'own-apple'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:2,phase:1,pass,log,msg:'own-apple',logdata:'own-plum'\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:3,phase:1,pass,log,msg:'own-apple'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:4,phase:2,pass,log,msg:'own-apple'\"\n";f.close();modsecurity::RulesSet r;std::cout<<"load="<<r.loadFromUri("/tmp/logdata.conf")<<"\n";for(auto m:{"GET","PUT","GET"}){modsecurity::Transaction t(&e,&r,nullptr);t.processURI("/",m,"1.1");t.processRequestHeaders();std::cout<<m<<":";for(auto &x:t.m_rulesMessages)std::cout<<x.m_rule.m_ruleId<<"["<<x.m_message<<"]("<<x.m_data<<") ";std::cout<<"\n";}}
