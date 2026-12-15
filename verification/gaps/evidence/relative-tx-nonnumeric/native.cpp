#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <iostream>
#include <string>

int main() {
    const std::string source =
        "SecRuleEngine On\n"
        "SecAction \"id:82801,phase:1,pass,nolog,setvar:TX.fruit=pear,setvar:TX.fruit=+2\"\n"
        "SecAction \"id:82802,phase:1,pass,nolog,setvar:TX.negative=plum,setvar:TX.negative=-2\"\n"
        "SecAction \"id:82805,phase:1,pass,nolog,setvar:TX.missing=+2\"\n"
        "SecAction \"id:82806,phase:1,pass,nolog,setvar:TX.literal=2\"\n"
        "SecRule TX:fruit \"@streq 2\" \"id:82803,phase:2,deny,status:451,msg:'fruit_plus'\"\n"
        "SecRule TX:negative \"@streq -2\" \"id:82804,phase:2,deny,status:452,msg:'plum_minus'\"\n"
        "SecRule TX:missing \"@streq 2\" \"id:82807,phase:2,deny,status:453,msg:'missing_plus'\"\n"
        "SecRule TX:literal \"@streq 2\" \"id:82808,phase:2,deny,status:454,msg:'literal_control'\"\n";
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const int loaded = rules.load(source.c_str());
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) {
        std::cerr << rules.getParserError() << '\n';
        return 1;
    }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    tx.processURI("/synthetic", "GET", "HTTP/1.1");
    std::cout << "headers=" << tx.processRequestHeaders() << '\n';
    modsecurity::ModSecurityIntervention intervention{};
    std::cout << "phase2=" << tx.processRequestBody() << '\n';
    const int hit = tx.intervention(&intervention);
    std::cout << "hit=" << hit << " status=" << intervention.status << '\n';
}
