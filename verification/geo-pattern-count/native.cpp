// Offline fresh-process native public API probe; inputs are fixture addresses.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <cstdlib>
#include <iostream>
#include <string>
int main(int argc, char **argv) {
    if (argc < 4 || argc > 5) return 2;
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    std::string op = argc == 5 ? argv[4] : "@streq";
    std::string source = "SecRuleEngine On\nSecGeoLookupDb " + std::string(argv[1]) + "\n"
        "SecRule REQUEST_HEADERS:X-Address \"@geoLookup\" \"id:279301,phase:1,pass,setvar:tx.hit=1\"\n"
        "SecRule " + std::string(argv[2]) + " \"" + op + " " + std::string(argv[3]) + "\" \"id:279302,phase:2,deny,status:409,setvar:tx.times=+1,msg:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.name=%{MATCHED_VAR_NAME},setvar:tx.value=%{MATCHED_VAR}\"\n";
    source += "SecRule REQUEST_METHOD \"@geoLookup\" \"id:279303,phase:1,pass\"\n";
    std::cout << "INPUT\n" << source;
    int loaded = rules.load(source.c_str(), "geo-configured");
    std::cout << "LOAD " << (loaded >= 0) << "\n";
    if (loaded < 0) { std::cerr << rules.getParserError(); return 0; }
    for (const std::string value : {"200.249.12.31", "81.2.69.160", "192.0.2.1", "::1", "", "127.0.0.1"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/fixture", "GET", "1.1");
        tx.addRequestHeader("X-Address", value);
        int headers = tx.processRequestHeaders();
        int phase = tx.processRequestBody();
        std::cout << "HEADERS " << headers << "\n";
        modsecurity::ModSecurityIntervention intervention{};
        intervention.status = 200;
        bool disruptive = tx.intervention(&intervention);
        std::cout << "VALUE [" << value << "] BODY_RETURN " << phase << " DENY " << disruptive << " STATUS " << intervention.status << '\n';
        for (const auto &message : tx.m_rulesMessages) {
            if (!message.m_message.empty()) std::cout << "MESSAGE [" << message.m_message << "]\n";
        }
        for (const std::string key : {"name", "value", "times"}) {
            auto field = tx.m_collections.m_tx_collection->resolveFirst(key);
            std::cout << "TX:" << key << "=[" << (field ? *field : "") << "]\n";
        }
        for (const std::string name : {"COUNTRY_CODE", "COUNTRY_NAME", "COUNTRY_CONTINENT", "CITY", "POSTAL_CODE", "LATITUDE", "LONGITUDE"}) {
            auto field = tx.m_variableGeo.resolveFirst(name);
            std::cout << name << "=[" << (field ? *field : "") << "]\n";
        }
        free(intervention.url); free(intervention.log);
    }
}
