#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <iostream>
int main() {
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 const char *text = "SecRuleEngine On\nSecRule REQUEST_HEADERS_NAMES \"^.*$\" \"phase:2,setvar:'tx.header_name_%{TX.0}=/%{TX.0}/',deny,t:lowercase,capture,id:500065,msg:'Illegal header [%{MATCHED_VAR}]',logdata:'Restricted header detected: %{MATCHED_VAR}',chain\"\nSecRule TX:/^header_name_/ \"@within /name1/restricted/name3/\" \"status:437\"\n";
 if (rules.load(text) < 0) { std::cerr << "load failed\n"; return 2; }
 modsecurity::Transaction tx(&engine, &rules, nullptr);
 tx.processConnection("200.249.12.31",123,"200.249.12.31",80); tx.processURI("/","GET","HTTP/1.1");
 tx.addRequestHeader("Host","localhost"); tx.addRequestHeader("Restricted","attack"); tx.addRequestHeader("Other","Value"); tx.addRequestHeader("Content-Length","0");
 auto h=tx.processRequestHeaders(); auto b=tx.processRequestBody(); modsecurity::ModSecurityIntervention i{}; bool has=tx.intervention(&i);
 std::cout << "headers_return=" << h << " body_return=" << b << " intervention=" << has;
 if (has) { std::cout << " status=" << i.status; modsecurity::msc_intervention_cleanup(&i); }
 std::cout << "\n";
}
