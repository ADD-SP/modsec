#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
using namespace modsecurity;
int run(const char* label,const char* target,const char* op,const char* arg) {
 std::string rules="SecRuleEngine On\nSecRule ARGS:keyI \"@contains value\" \"id:99101,phase:1,deny,status:453,chain\"\nSecRule ARGS:keyII \"@contains other_value\" \"chain\"\nSecRule "+std::string(target)+" \""+op+" "+arg+"\" \"id:99103\"\n";
 ModSecurity m; RulesSet rs; int loaded=rs.load(rules.c_str(),"official-pair"); std::cout<<label<<" load="<<loaded<<" errors="<<rs.m_parserError.str();
 if(loaded<0){std::cout<<"\n";return 0;} Transaction tx(&m,&rs,nullptr); tx.processConnection("127.0.0.1",1234,"127.0.0.1",80); tx.processURI("/?keyI=value&keyII=other_value","GET","1.1"); tx.addRequestHeader("Host","localhost"); tx.processRequestHeaders(); ModSecurityIntervention i{}; bool b=tx.intervention(&i); std::cout<<" intervention="<<b<<" status="<<i.status<<"\n"; return 0;
}
int main(){run("candidate-keyI","MATCHED_VARS","@contains","value");run("candidate-keyII","MATCHED_VARS","@contains","other_value");}
