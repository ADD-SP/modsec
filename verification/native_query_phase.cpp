// Reproducible benign v3.0.17 check for URI query arguments across phases.
#include <iostream>
#include <string>

#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"

int main() {
    const std::string rules_text =
        "SecRuleEngine On\n"
        "SecRule ARGS_GET:fruit \"@streq query\" \"id:209903,phase:1,pass,nolog\"\n"
        "SecRule ARGS_POST:color \"@streq green\" \"id:209904,phase:2,pass,nolog\"\n"
        "SecRule ARGS \"@contains query\" \"id:209905,phase:2,deny,status:403\"\n"
        "SecRule ARGS:color \"@streq green\" \"id:209906,phase:2,deny,status:403\"\n";
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const int loaded = rules.load(rules_text.c_str());
    std::cout << "load=" << loaded << " err=" << rules.getParserError() << '\n';
    if (loaded != 4) return 2;

    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processURI("/?fruit=query&keep=query", "POST", "HTTP/1.1");
    tx.addRequestHeader("Content-Type", "application/x-www-form-urlencoded");
    const int headers = tx.processRequestHeaders();
    const std::string body = "color=green";
    tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
    const int body_result = tx.processRequestBody();
    modsecurity::ModSecurityIntervention intervention{};
    const bool intervened = tx.intervention(&intervention);
    std::cout << "headers=" << headers << " body=" << body_result
              << " intervention=" << intervened
              << " status=" << intervention.status << '\n';
    return intervened && intervention.status == 403 ? 0 : 1;
}
