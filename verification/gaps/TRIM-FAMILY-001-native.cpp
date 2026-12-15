#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
int main(){ modsecurity::ModSecurity e; for(auto t:{"trim","trimLeft","trimRight"}) for(auto input:{std::string("\v pear\t\v"),std::string("pear"),std::string("plum")}) { modsecurity::RulesSet r; std::string s="SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq pear\" \"id:81234,phase:1,deny,status:403,t:"+std::string(t)+"\"\n"; int l=r.load(s.c_str(),"trim"); modsecurity::Transaction x(&e,&r,nullptr); x.processConnection("127.0.0.1",1234,"127.0.0.1",80); x.processURI("/fruit",input.c_str(),"1.1"); int h=x.processRequestHeaders(); modsecurity::ModSecurityIntervention i{}; bool hit=x.intervention(&i); std::cout<<t<<" input="; for(unsigned char c:input)std::cout<<std::hex<<(int)c<<","; std::cout<<std::dec<<" load="<<l<<" headers="<<h<<" hit="<<hit<<" status="<<(hit?i.status:0)<<"\n"; } }
