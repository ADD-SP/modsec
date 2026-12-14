#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
using namespace modsecurity;
int run(const char* label,const char* rules_text,const char* fruit){ ModSecurity m; RulesSet r; int n=r.load(rules_text,"chain-probe"); std::cout<<label<<" load="<<n<<" err="<<r.m_parserError.str()<<"\n"; if(n<0)return 1; Transaction t(&m,&r,nullptr); t.processConnection("127.0.0.1",1234,"127.0.0.1",80); t.processURI("/","GET","1.1"); t.addRequestHeader("Host","localhost"); t.addRequestHeader("X-Fruit",fruit); t.processRequestHeaders(); ModSecurityIntervention i{}; bool b=t.intervention(&i); std::cout<<label<<" fruit="<<fruit<<" intervene="<<b<<" status="<<i.status<<"\n";return 0; }
int main(){const char* direct="SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:901,phase:1,deny,status:451\"\n"; const char* chain="SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:902,phase:1,deny,status:452,chain\"\nSecRule MATCHED_VAR \"@streq pear\" \"\"\n"; return run("direct",direct,"pear")|run("direct",direct,"apple")|run("chain",chain,"pear")|run("chain",chain,"apple");}
