#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
using namespace modsecurity;
int main() {
  ModSecurity ms; ms.setConnectorInformation("local compatibility probe");
  for (const std::string cfg : {"", "SecWebAppId fruit\n"}) {
    RulesSet rules;
    const std::string value = cfg.empty() ? "" : "fruit";
    const std::string text = "SecRuleEngine On\n" + cfg +
      "SecRule WEBAPPID \"@streq " + value + "\" \"id:9001,phase:1,pass,setvar:tx.label=%{WEBAPPID}\"\n" +
      "SecRule TX:label \"@streq " + value + "\" \"id:9002,phase:1,deny,status:419\"\n";
    const int loaded = rules.load(text.c_str());
    std::cout << "CONFIG=" << (cfg.empty() ? "omitted" : "fruit")
              << " LOAD=" << loaded << " ERROR=" << rules.getParserError() << "\n";
    Transaction tx(&ms, &rules, nullptr);
    tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    tx.processURI("/", "GET", "1.1"); tx.addRequestHeader("Host", "localhost");
    const int rc = tx.processRequestHeaders(); ModSecurityIntervention intervention{};
    const bool has = tx.intervention(&intervention);
    std::cout << "HEADER=" << rc << " INTERVENTION=" << has;
    if (has) std::cout << " STATUS=" << intervention.status;
    std::cout << "\n";
  }

  // Distinct immutable RulesSet objects prove that expansion is attached to
  // the selected ruleset rather than leaking through process/global state.
  for (const std::string app : {"mango", "guava"}) {
    RulesSet rules;
    const std::string text = "SecRuleEngine On\nSecWebAppId " + app +
      "\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9010,phase:1,pass,setvar:tx.label=%{WEBAPPID}\"\n" +
      "SecRule TX:label \"@streq " + app +
      "\" \"id:9011,phase:1,deny,status:421\"\n";
    const int loaded = rules.load(text.c_str());
    Transaction tx(&ms, &rules, nullptr);
    tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    tx.processURI("/", "GET", "1.1"); tx.addRequestHeader("Host", "localhost");
    const int rc = tx.processRequestHeaders(); ModSecurityIntervention intervention{};
    const bool has = tx.intervention(&intervention);
    std::cout << "ISOLATED=" << app << " LOAD=" << loaded
              << " HEADER=" << rc << " INTERVENTION=" << has;
    if (has) std::cout << " STATUS=" << intervention.status;
    std::cout << "\n";
  }

  // Empty TX target predicate is valid here, avoiding the native parser's
  // rejection of an empty @streq operand for a direct WEBAPPID rule.
  {
    RulesSet rules;
    const std::string text =
      "SecRuleEngine On\n"
      "SecRule REQUEST_METHOD \"@streq GET\" \"id:9020,phase:1,pass,setvar:tx.label=%{WEBAPPID}\"\n"
      "SecRule TX:label \"@rx ^$\" \"id:9021,phase:1,deny,status:422\"\n";
    const int loaded = rules.load(text.c_str());
    Transaction tx(&ms, &rules, nullptr);
    tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    tx.processURI("/", "GET", "1.1"); tx.addRequestHeader("Host", "localhost");
    const int rc = tx.processRequestHeaders(); ModSecurityIntervention intervention{};
    const bool has = tx.intervention(&intervention);
    std::cout << "OMITTED_ASSIGNMENT LOAD=" << loaded << " HEADER=" << rc
              << " INTERVENTION=" << has;
    if (has) std::cout << " STATUS=" << intervention.status;
    std::cout << "\n";
  }

  // Negative control: without the assignment, TX:label is absent; the same
  // empty regex must not match it.
  {
    RulesSet rules;
    const std::string text =
      "SecRuleEngine On\n"
      "SecRule REQUEST_METHOD \"@streq GET\" \"id:9030,phase:1,pass\"\n"
      "SecRule TX:label \"@rx ^$\" \"id:9031,phase:1,deny,status:423\"\n";
    const int loaded = rules.load(text.c_str());
    Transaction tx(&ms, &rules, nullptr);
    tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    tx.processURI("/", "GET", "1.1"); tx.addRequestHeader("Host", "localhost");
    const int rc = tx.processRequestHeaders(); ModSecurityIntervention intervention{};
    const bool has = tx.intervention(&intervention);
    std::cout << "ABSENT_CONTROL LOAD=" << loaded << " HEADER=" << rc
              << " INTERVENTION=" << has;
    if (has) std::cout << " STATUS=" << intervention.status;
    std::cout << "\n";
  }
}
