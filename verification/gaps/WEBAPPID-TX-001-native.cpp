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
}
