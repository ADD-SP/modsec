#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
int main(){ modsecurity::ModSecurity m; modsecurity::RulesSet r; const char*s="SecRuleEngine On\nSecRule REQUEST_HEADERS \"@streq ripe\" \"id:92301,phase:1,pass,nolog,setvar:TX.hits=+1,chain\"\nSecRule TX:hits \"@streq 2\" \"nolog,setvar:TX.child=ran\"\nSecRule TX:hits \"@streq 2\" \"id:92302,phase:1,deny,status:429\"\n"; std::cout<<"load="<<r.load(s)<<"\n"; modsecurity::Transaction t(&m,&r,nullptr); t.addRequestHeader("X-Fruit","ripe");t.addRequestHeader("x-fruit","ripe");t.processRequestHeaders();modsecurity::ModSecurityIntervention i{};int rc=t.intervention(&i);std::cout<<"both rc="<<rc<<" status="<<i.status<<"\n"; modsecurity::Transaction n(&m,&r,nullptr);n.addRequestHeader("X-Fruit","green");n.processRequestHeaders();modsecurity::ModSecurityIntervention j{};rc=n.intervention(&j);std::cout<<"neither rc="<<rc<<" status="<<j.status<<"\n"; }
