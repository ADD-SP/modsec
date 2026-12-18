// Native-only v3.0.17 public API control. Build/run command is recorded in README.txt.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <string>
int main() {
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 const std::string text = "SecRuleEngine On\nSecRule REQUEST_URI \"^.*$\" \"phase:2,deny,capture,id:1,msg:'MatchedVar On Msg: [%{MATCHED_VAR}]',logdata:'MatchedVar On LogData %{MATCHED_VAR}',chain\"\nSecRule REQUEST_HEADERS \"^.*$\" \"status:437\"\n";
 if (rules.load(text.c_str()) < 0) { std::cerr << "load failed\n"; return 2; }
 for (const std::string encoding : {"deflate", "identity", "gzip"}) {
  modsecurity::Transaction tx(&engine, &rules, nullptr);
  tx.processConnection("200.249.12.31",123,"200.249.12.31",80); tx.processURI("/match-this","GET","HTTP/1.1");
  tx.addRequestHeader("Host","localhost"); tx.addRequestHeader("Content-Length","0"); tx.addRequestHeader("Transfer-Encoding",encoding);
  tx.processRequestHeaders(); tx.processRequestBody(); modsecurity::ModSecurityIntervention i{}; bool has=tx.intervention(&i);
  std::cout << "Transfer-Encoding=" << encoding << " intervention=" << has; if(has){std::cout << " status=" << i.status; modsecurity::msc_intervention_cleanup(&i);} std::cout << '\n';
 }
}
