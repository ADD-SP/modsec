#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <iostream>

int main() {
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const char *source =
        "SecRuleEngine On\n"
        "SecAction \"id:1,phase:1,pass,nolog,setvar:TX.early=%{RESPONSE_STATUS}\"\n"
        "SecAction \"id:2,phase:3,pass,nolog,setvar:TX.later=%{RESPONSE_STATUS},setvar:TX.protocol=%{RESPONSE_PROTOCOL},setvar:TX.alias=%{STATUS}\"\n"
        "SecRule TX:early \"@streq 201\" \"id:3,phase:3,deny,status:417\"\n"
        "SecRule TX:later \"@streq 201\" \"id:4,phase:3,pass,nolog,setvar:TX.label=pear\"\n"
        "SecRule TX:protocol \"@streq HTTP/1.1\" \"id:5,phase:3,pass,nolog,setvar:TX.label=apple\"\n"
        "SecRule TX:later|TX:protocol \"@within 201 HTTP/1.1\" \"id:6,phase:3,deny,status:419\"\n";
    if (rules.load(source) < 0) {
        std::cerr << rules.getParserError() << '\n';
        return 2;
    }

    modsecurity::Transaction transaction(&engine, &rules, nullptr);
    transaction.processRequestHeaders();
    transaction.processResponseHeaders(201, "HTTP/1.1 201 Created");
    modsecurity::ModSecurityIntervention intervention{};
    int rc = transaction.intervention(&intervention);
    std::cout << "present result=" << rc;
    if (rc == 1) std::cout << " status=" << intervention.status;
    std::cout << '\n';

    modsecurity::Transaction absent(&engine, &rules, nullptr);
    absent.processRequestHeaders();
    absent.processResponseHeaders(0, "");
    modsecurity::ModSecurityIntervention absent_intervention{};
    rc = absent.intervention(&absent_intervention);
    std::cout << "absent-like result=" << rc;
    if (rc == 1) std::cout << " status=" << absent_intervention.status;
    std::cout << '\n';
    return 0;
}
