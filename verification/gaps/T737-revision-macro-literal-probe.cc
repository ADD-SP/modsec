#include <modsecurity/rule_message.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
int main(){modsecurity::ModSecurity e;modsecurity::RulesSet rs;std::string r="SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:41991,phase:1,pass,nolog,setvar:'tx.fruit=apple',rev:'%{TX.fruit}',setvar:'tx.revision=%{RULE:rev}'\"\nSecRule TX:revision \"@rx ^\" \"id:41992,phase:1,pass,log,msg:'revision-bytes',logdata:'[%{TX.revision}]'\"\n";std::cout<<"load="<<rs.load(r.c_str())<<" err="<<rs.getParserError()<<"\n";modsecurity::Transaction t(&e,&rs,nullptr);t.processConnection("127.0.0.1",1234,"127.0.0.1",80);t.processURI("/fruit","GET","1.1");t.addRequestHeader("Host","fruit.invalid");t.processRequestHeaders();for(auto&m:t.m_rulesMessages)std::cout<<m.m_message<<" data="<<m.m_data<<"\n";}
