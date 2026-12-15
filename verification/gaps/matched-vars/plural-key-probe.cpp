#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
using namespace modsecurity;
int main(){for(auto target:{"MATCHED_VARS:keyI","MATCHED_VARS:keyII","MATCHED_VARS_NAMES:keyI","MATCHED_VARS_NAMES:ARGS:keyI","MATCHED_VARS_NAMES:ARGS"}){ModSecurity m;RulesSet rs;std::string r="SecRuleEngine On\nSecRule ARGS:keyI \"@streq value\" \"id:1001,phase:1,deny,status:453,chain\"\nSecRule ARGS:keyII \"@streq other_value\" \"chain\"\nSecRule "+std::string(target)+" \"@rx .\" \"id:1003\"\n";int x=rs.load(r.c_str(),"x");Transaction t(&m,&rs,nullptr);t.processConnection("127.0.0.1",1,"127.0.0.1",80);t.processURI("/?keyI=value&keyII=other_value","GET","1.1");t.addRequestHeader("Host","x");t.processRequestHeaders();ModSecurityIntervention i{};std::cout<<target<<" load="<<x<<" int="<<t.intervention(&i)<<" status="<<i.status<<"\n";}}
