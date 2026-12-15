#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>

int main() {
  modsecurity::ModSecurity engine;
  for (const char *transformation : {"t:lowercase", "t:none"}) {
    modsecurity::RulesSet rules;
    const std::string source = std::string("SecRuleEngine On\n") +
      "SecAction \"id:98210,phase:1,setvar:TX.fruit_apple=Apple,pass,nolog\"\n" +
      "SecRule TX:/^fruit_apple$/ \"@streq apple\" \"id:98211,phase:1,deny,status:421," + transformation + "\"\n";
    const int loaded = rules.load(source.c_str(), "selected-tx-transform-probe");
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
    tx.processURI("/fruit", "GET", "1.1");
    const int headers = tx.processRequestHeaders();
    modsecurity::ModSecurityIntervention intervention{};
    const bool hit = tx.intervention(&intervention);
    std::cout << transformation << " loaded=" << loaded
              << " headers=" << headers << " intervention=" << hit
              << " status=" << (hit ? intervention.status : 0) << '\n';
  }
}
