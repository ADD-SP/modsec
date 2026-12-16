#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
using namespace modsecurity;
int main(){ModSecurity e;RulesSet r;std::string c="SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:991651,phase:5,pass,log,msg:'fruit apple',setvar:TX.counter=+1\"\n";std::cout<<"load="<<r.load(c.c_str())<<" ";for(int n=1;n<=3;n++){Transaction t(&e,&r,nullptr);t.processConnection("127.0.0.1",1,"127.0.0.1",80);t.processURI("/","GET","HTTP/1.1");t.processRequestHeaders();t.processRequestBody();t.processResponseHeaders(200,"HTTP/1.1");t.processResponseBody();std::cout<<"tx"<<n;for(int i=0;i<3;i++){int x=t.processLogging();std::cout<<" call"<<i+1<<"="<<x<<" messages="<<t.m_rulesMessages.size();}std::cout<<"; ";}}
