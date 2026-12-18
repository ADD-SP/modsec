#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
int main(int argc, char **argv) {
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    if (argc > 1) {
        modsecurity::RulesSet rules;
        std::string source = "SecGeoLookupDb " + std::string(argv[1]) + "\n";
        int loaded = rules.load(source.c_str(), "geo-profile");
        std::cout << "INPUT " << source << "LOAD " << loaded << " ERROR " << rules.getParserError() << '\n';
        return 0;
    }
    for (const std::string operand : {"@geoLookup", "!@geoLookup", "@GeOlOoKuP   ", "@geoLookup fabric", "!@geoLookup fabric", "@geoLookup\tfabric"}) {
        const std::string source = "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Textile \"" + operand + "\" \"id:277801,phase:1,deny,status:409\"\n";
        modsecurity::RulesSet rules;
        int loaded = rules.load(source.c_str(), "geo-profile");
        std::cout << "INPUT " << source << "LOAD " << loaded << " ERROR " << rules.getParserError() << '\n';
        if (loaded < 0) continue;
        for (const std::string value : {"linen", "", "@geoLookup fabric"}) {
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            tx.processURI("/textile", "GET", "1.1");
            tx.addRequestHeader("X-Textile", value.c_str());
            int phase = tx.processRequestHeaders();
            modsecurity::ModSecurityIntervention intervention{};
            intervention.status = 200;
            bool disruptive = tx.intervention(&intervention);
            std::cout << "VALUE [" << value << "] PHASE " << phase << " INTERVENTION " << disruptive << " STATUS " << intervention.status << '\n';
        }
    }
}
