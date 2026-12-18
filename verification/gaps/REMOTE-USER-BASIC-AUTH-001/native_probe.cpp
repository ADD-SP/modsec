// Benign in-memory REMOTE_USER absence probe; never supplies Authorization.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
int main() {
  for (const char *headers : {"", "X-Ordinary: value\n"}) {
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const std::string text = "SecRuleEngine On\nSecRule REMOTE_USER \"@streq x\" \"id:1001,phase:1,deny,status:403,log,msg:'remote user matched'\"\n";
    std::cout << "LOAD " << rules.load(text.c_str(), "in-memory") << '\n';
    modsecurity::Transaction tx(&engine, &rules, "probe", nullptr);
    tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
    tx.processURI("/", "GET", "1.1");
    tx.addRequestHeader("Host", "localhost");
    if (*headers) tx.addRequestHeader("X-Ordinary", "value");
    tx.processRequestHeaders();
    modsecurity::ModSecurityIntervention intervention; intervention.status = 200; intervention.url = nullptr; intervention.log = nullptr; intervention.disruptive = 0; const int has_intervention = msc_intervention(&tx, &intervention); std::cout << "INTERVENTION " << has_intervention << " STATUS " << intervention.status << '\n';
  }
}
