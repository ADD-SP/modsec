#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
using namespace modsecurity;
int run(const char *label, const std::string &rules_text, const char *fruit) {
 ModSecurity m; RulesSet rules; int loaded=rules.load(rules_text.c_str(), "matched-vars-probe");
 std::cout<<label<<" fruit="<<fruit<<" load="<<loaded<<" parser_errors="<<rules.m_parserError.str()<<'\n';
 if(loaded<0)return 1; Transaction tx(&m,&rules,nullptr);
 tx.processConnection("127.0.0.1",1234,"127.0.0.1",80); tx.processURI("/","GET","1.1");
 tx.addRequestHeader("Host","localhost"); tx.addRequestHeader("X-Fruit",fruit);
 int headers=tx.processRequestHeaders(); ModSecurityIntervention intervention{}; bool blocked=tx.intervention(&intervention);
 std::cout<<label<<" headers="<<headers<<" intervention="<<blocked<<" status="<<intervention.status<<'\n'; return 0;
}
int main(){
 const std::string direct="SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:98101,phase:1,deny,status:451\"\n";
 const std::string chain="SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:98201,phase:1,deny,status:452,chain\"\nSecRule MATCHED_VARS \"@streq pear\" \"id:98202\"\n";
 int rc=0; rc|=run("direct",direct,"pear"); rc|=run("direct",direct,"apple");
 rc|=run("chain",chain,"pear"); rc|=run("chain",chain,"apple"); return rc;
}
