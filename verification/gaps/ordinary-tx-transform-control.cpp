#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>

int main() {
  modsecurity::ModSecurity engine;
  for (const char *policy : {"t:lowercase", "t:none"}) {
    modsecurity::RulesSet rules;
    const std::string source = std::string("SecRuleEngine On\n") +
      "SecAction \"id:98200,phase:1,setvar:TX.fruit=Apple,pass,nolog\"\n" +
      "SecRule TX:fruit \"@streq apple\" \"id:98201,phase:1,deny,status:421," + policy + "\"\n";
    const int loaded = rules.load(source.c_str(), "ordinary-tx-transform-control");
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
    tx.processURI("/fruit", "GET", "1.1");
    const int headers = tx.processRequestHeaders();
    modsecurity::ModSecurityIntervention intervention{};
    const bool hit = tx.intervention(&intervention);
    std::cout << policy << " loaded=" << loaded << " headers=" << headers
              << " intervention=" << hit << " status=" << (hit ? intervention.status : 0) << '\n';
  }
}
