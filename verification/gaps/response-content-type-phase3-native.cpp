#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
using namespace modsecurity;
int main() {
  ModSecurity engine; RulesSet rules;
  const char *text = "SecRuleEngine On\n"
    "SecRule RESPONSE_CONTENT_TYPE \"@streq text/pear\" \"id:71601,phase:3,pass,setvar:TX.kind=%{RESPONSE_CONTENT_TYPE}\"\n"
    "SecRule TX:kind \"@streq text/pear\" \"id:71602,phase:3,deny,status:462\"\n"
    "SecRule RESPONSE_CONTENT_TYPE \"@streq text/plum\" \"id:71603,phase:3,deny,status:463\"\n";
  if (rules.load(text) < 0) { std::cerr << rules.m_parserError.str() << '\n'; return 2; }
  const char *values[] = {"text/pear", "text/pear; charset=utf-8", "text/plum; charset=utf-8", nullptr};
  for (const char *value : values) {
    Transaction tx(&engine, &rules, nullptr);
    int rc=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
    if (rc>=0) rc=tx.processURI("/synthetic","GET","1.1");
    if (rc>=0) rc=tx.processRequestHeaders();
    if (value && rc>=0) rc=tx.addResponseHeader("Content-Type",value);
    if (rc>=0) rc=tx.processResponseHeaders(200,"HTTP/1.1");
    ModSecurityIntervention i{}; bool blocked=tx.intervention(&i);
    std::cout << "value=" << (value?value:"<absent>") << " request=" << rc
      << " intervention=" << blocked << " status=" << (blocked?i.status:0);
    for (const auto &m:tx.m_rulesMessages) std::cout << " rule=" << m.m_rule.m_ruleId;
    std::cout << '\n';
  }
  // An independent phase-1 rule set demonstrates that the variable is not
  // visible before response headers are processed (even if supplied later).
  RulesSet early_rules;
  const char *early_text = "SecRuleEngine On\n"
    "SecRule RESPONSE_CONTENT_TYPE \"@streq text/pear\" \"id:71604,phase:1,deny,status:464\"\n";
  if (early_rules.load(early_text) < 0) { std::cerr << early_rules.m_parserError.str() << '\n'; return 2; }
  Transaction early(&engine, &early_rules, nullptr);
  int early_rc=early.processConnection("127.0.0.1",12345,"127.0.0.1",80);
  if (early_rc>=0) early_rc=early.processURI("/synthetic","GET","1.1");
  if (early_rc>=0) early_rc=early.processRequestHeaders();
  ModSecurityIntervention early_i{}; bool early_blocked=early.intervention(&early_i);
  std::cout << "early-before-response request=" << early_rc
    << " intervention=" << early_blocked << " status=" << (early_blocked?early_i.status:0) << '\n';
  if (early_rc>=0) early_rc=early.addResponseHeader("Content-Type","text/pear");
  if (early_rc>=0) early_rc=early.processResponseHeaders(200,"HTTP/1.1");
  std::cout << "early-after-response response=" << early_rc << '\n';
}
