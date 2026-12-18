#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
int main() {
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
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
    for (const std::string path : {"/tmp/geo-profile-no-such-db", "/dev/null", "/opt/modsecurity-3.0.17/test/test-cases/data/GeoIP2-City-Test.mmdb", "/opt/modsecurity-3.0.17/test/test-cases/data/geo/GeoIPCity.dat"}) {
        modsecurity::RulesSet rules;
        std::string source = "SecGeoLookupDb " + path + "\n";
        int loaded = rules.load(source.c_str(), "geo-profile");
        std::cout << "INPUT " << source << "LOAD " << loaded << " ERROR " << rules.getParserError() << '\n';
    }
}
