// Public-API author self-test: paired synthetic transaction and host intervention.
#include <iostream>
#include <memory>
#include <string>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"

int main() {
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const std::string source =
        "SecRuleEngine On\n"
        "SecRule REQUEST_URI \"@contains /fjord\" \"id:990001,phase:1,pass,setvar:tx.fjord=1\"\n"
        "SecRule TX:fjord \"@streq 1\" \"id:990002,phase:1,deny,status:418\"\n";
    if (rules.load(source.c_str()) < 0) return 1;
    auto tx = std::make_unique<modsecurity::Transaction>(&engine, &rules, nullptr);
    if (tx->processConnection("127.0.0.1", 12345, "127.0.0.1", 80) < 0) return 2;
    if (tx->processURI("/fjord/test", "GET", "1.1") < 0) return 3;
    if (tx->processRequestHeaders() < 0) return 4;
    if (tx->processRequestBody() < 0) return 5;
    modsecurity::ModSecurityIntervention intervention{};
    const bool has_intervention = tx->intervention(&intervention);
    const bool ok = has_intervention && intervention.status == 418 && intervention.disruptive;
    if (intervention.url) free(intervention.url);
    if (intervention.log) free(intervention.log);
    if (!ok) {
        std::cerr << "expected TX write/read to cause host-visible HTTP 418 intervention\n";
        return 6;
    }
    tx->processLogging();
    std::cout << "PASS: synthetic URI -> TX write/read -> host intervention status 418\n";
    return 0;
}
