// Offline fresh-process native public API probe; inputs are fixture addresses.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <cstdlib>
#include <iostream>
#include <string>
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    std::string source = "SecRuleEngine On\nSecGeoLookupDb " + std::string(argv[1]) + "\n"
        "SecRule REQUEST_HEADERS:X-Address \"@geoLookup\" \"id:279301,phase:1,pass,setvar:tx.hit=1\"\n"
        "SecRule GEO:COUNTRY_CODE \"@streq BR\" \"id:279302,phase:1,deny,status:409,msg:'%{GEO.CITY}'\"\n";
    std::cout << "INPUT\n" << source;
    int loaded = rules.load(source.c_str(), "geo-configured");
    std::cout << "LOAD " << (loaded >= 0) << "\n";
    if (loaded < 0) { std::cerr << rules.getParserError(); return 0; }
    for (const std::string value : {"200.249.12.31", "81.2.69.160", "192.0.2.1", "::1", "", "127.0.0.1"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/fixture", "GET", "1.1");
        tx.addRequestHeader("X-Address", value);
        int phase = tx.processRequestHeaders();
        modsecurity::ModSecurityIntervention intervention{};
        intervention.status = 200;
        bool disruptive = tx.intervention(&intervention);
        std::cout << "VALUE [" << value << "] PHASE " << phase << " DENY " << disruptive << " STATUS " << intervention.status << '\n';
        for (const std::string name : {"COUNTRY_CODE", "COUNTRY_NAME", "COUNTRY_CONTINENT", "CITY", "POSTAL_CODE", "LATITUDE", "LONGITUDE"}) {
            auto field = tx.m_variableGeo.resolveFirst(name);
            std::cout << name << "=[" << (field ? *field : "") << "]\n";
        }
        free(intervention.url); free(intervention.log);
    }
}
