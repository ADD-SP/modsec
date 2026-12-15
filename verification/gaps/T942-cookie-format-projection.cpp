#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
#include <memory>
int main(){modsecurity::ModSecurity m; for(const char* f:{"0","2","3","4"}) { std::ofstream o("/tmp/t942-proj.conf"); o<<"SecCookieFormat "<<f<<"\nSecRuleEngine On\nSecRule REQUEST_COOKIES:fruit \"@streq pear\" \"id:94201,phase:1,deny,status:403\"\n"; o.close(); modsecurity::RulesSet r; int n=r.loadFromUri("/tmp/t942-proj.conf"); std::cout<<"format="<<f<<" load="<<n; if(n>=0){modsecurity::Transaction t(&m,&r,nullptr); t.processConnection("127.0.0.1",12345,"127.0.0.1",80); t.processURI("/","GET","1.1"); t.addRequestHeader("Cookie","fruit=pear"); t.processRequestHeaders(); modsecurity::ModSecurityIntervention i{}; msc_intervention(&t,&i); std::cout<<" intervention="<<i.status<<" disruptive="<<i.disruptive; } std::cout<<"\n"; }}
