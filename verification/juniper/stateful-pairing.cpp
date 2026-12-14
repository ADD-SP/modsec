#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <cstdlib>
#include <vector>
#include <string>
static std::vector<int> *ids;
static void cb(void*,const void*p){if(p)ids->push_back(static_cast<const modsecurity::RuleMessage*>(p)->m_rule.m_ruleId);}
static std::string rules="SecRuleEngine On\nSecCollectionTimeout 600\nSecDataDir /tmp\nSecRule REMOTE_ADDR \"@streq 192.0.2.10\" \"id:810001,phase:1,initcol:ip=%{REMOTE_ADDR},pass,log\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:810002,phase:1,setvar:ip.counter=+1,pass,log\"\nSecRule IP:counter \"@gt 1\" \"id:810003,phase:1,pass,log\"\n";
static std::vector<int> run(modsecurity::ModSecurity&e,modsecurity::RulesSet&r,const char*ip){modsecurity::Transaction t(&e,&r,nullptr);std::vector<int> got;ids=&got;t.processConnection(ip,12345,"127.0.0.1",80);t.processURI("/","GET","HTTP/1.1");t.processRequestHeaders();t.processRequestBody();t.processResponseHeaders(200,"HTTP/1.1");t.processResponseBody();t.processLogging();return got;}
static void expect(const char *label, const std::vector<int> &actual,
                   std::vector<int> expected) {
  if (actual != expected) {
    std::cerr << label << " typed RuleMessage ID mismatch\n";
    std::exit(1);
  }
  std::cout << label << " typed RuleMessage IDs:";
  for (int id : actual) std::cout << " " << id;
  std::cout << "\n";
}
int main(){
  modsecurity::ModSecurity engine;
  engine.setServerLogCb(cb,modsecurity::RuleMessageLogProperty);
  modsecurity::RulesSet ruleset;
  if (ruleset.load(rules.c_str()) != 3) return 2;
  // initcol is intentionally isolated in its own first phase-1 rule. The
  // following phase-1 rule independently writes the same literal IP key.
  expect("same-ip transaction 1",run(engine,ruleset,"192.0.2.10"),{810001,810002});
  expect("same-ip transaction 2",run(engine,ruleset,"192.0.2.10"),{810001,810002,810003});
  // Different literal IP must not read the first IP's persisted counter.
  expect("different-ip negative control",run(engine,ruleset,"192.0.2.11"),{810002});
  // A fresh engine/rule set has no state inherited from the preceding engine.
  modsecurity::ModSecurity fresh;
  fresh.setServerLogCb(cb,modsecurity::RuleMessageLogProperty);
  modsecurity::RulesSet fresh_rules;
  if (fresh_rules.load(rules.c_str()) != 3) return 2;
  expect("fresh-engine isolation",run(fresh,fresh_rules,"192.0.2.10"),{810001,810002});
}
