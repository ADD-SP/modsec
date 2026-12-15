#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <vector>
#include <string>
using namespace modsecurity;
int run(const char *label, const std::string &rules_text, const std::vector<const char *> &fruits) {
 ModSecurity m; RulesSet rules; int loaded=rules.load(rules_text.c_str(), "matched-vars-probe");
 std::cout<<label<<" load="<<loaded<<" parser_errors="<<rules.m_parserError.str()<<'\n';
 if(loaded<0)return 1; Transaction tx(&m,&rules,nullptr);
 tx.processConnection("127.0.0.1",1234,"127.0.0.1",80); tx.processURI("/","GET","1.1");
 tx.addRequestHeader("Host","localhost"); for (auto fruit : fruits) tx.addRequestHeader("X-Fruit",fruit);
 int headers=tx.processRequestHeaders(); ModSecurityIntervention intervention{}; bool blocked=tx.intervention(&intervention);
 std::cout<<label<<" headers="<<headers<<" values="<<fruits.size()<<" intervention="<<blocked<<" status="<<intervention.status<<'\n'; return 0;
}
int main(){
 const std::string direct="SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:98101,phase:1,deny,status:451\"\n";
 const std::string chain="SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:98201,phase:1,deny,status:452,chain\"\nSecRule MATCHED_VARS \"@streq pear\" \"id:98202\"\n";
 int rc=0; rc|=run("direct",direct,{"pear"}); rc|=run("direct",direct,{"apple"});
 const std::string transform_chain_a="SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:98501,phase:1,deny,status:457,t:lowercase,chain\"\nSecRule MATCHED_VAR \"@streq PEAR\" \"t:none\"\n";
 const std::string transform_chain_b="SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq PEAR\" \"id:98502,phase:1,deny,status:458,t:none,chain\"\nSecRule MATCHED_VAR \"@streq pear\" \"t:lowercase\"\n";
 rc|=run("member-transform-lowercase-none",transform_chain_a,{"PEAR"});
 rc|=run("member-transform-none-lowercase",transform_chain_b,{"PEAR"});
 rc|=run("chain-one",chain,{"pear"}); rc|=run("chain-one-miss",chain,{"apple"});
 rc|=run("chain-distinct",chain,{"apple","pear"});
 rc|=run("chain-repeat",chain,{"pear","pear"});
 const std::string missing="SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:98301,phase:1,chain\"\nSecRule MATCHED_VARS \"@streq pear\" \"id:98302\"\n";
 rc|=run("chain-missing",missing,{});
 const std::string plural=R"(SecRuleEngine On
SecRule REQUEST_HEADERS "@streq pear" "id:98401,phase:1,deny,status:456,chain"
SecRule &MATCHED_VARS "@eq 2" "id:98402"
)";
 for (const char *variant : {"count", "first", "second", "other"}) {
  std::string child = variant;
  if (child == "first") child = "MATCHED_VARS:X-First @streq pear";
  else if (child == "second") child = "MATCHED_VARS:X-Second @streq pear";
  else if (child == "other") child = "MATCHED_VARS:X-Missing @streq pear";
  else child = "&MATCHED_VARS @eq 2";
  auto at = plural.find("&MATCHED_VARS");
  std::string rules = plural; rules.replace(at, std::string("&MATCHED_VARS @eq 2").size(), child);
  ModSecurity m; RulesSet ruleset; int loaded=ruleset.load(rules.c_str(), "plural-probe");
  Transaction tx(&m,&ruleset,nullptr); tx.processConnection("127.0.0.1",1234,"127.0.0.1",80); tx.processURI("/","GET","1.1");
  tx.addRequestHeader("X-First","pear"); tx.addRequestHeader("X-Second","pear"); tx.processRequestHeaders(); ModSecurityIntervention intervention{}; bool blocked=tx.intervention(&intervention);
  std::cout<<"plural-"<<variant<<" load="<<loaded<<" errors="<<ruleset.m_parserError.str()<<" intervention="<<blocked<<" status="<<intervention.status<<"\n";
 }
 return rc;
}
