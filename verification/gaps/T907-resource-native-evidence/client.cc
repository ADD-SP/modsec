#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <string>
#include <cstring>
void run(modsecurity::ModSecurity& engine, modsecurity::RulesSet& rules, const char* uri) {
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    std::cout << "URI=" << uri << " processURI=" << tx.processURI(uri, "GET", "1.1");
    std::cout << " requestHeaders=" << tx.processRequestHeaders() << "\n";
    for (const auto& msg : tx.m_rulesMessages)
        std::cout << "RULE=" << msg.m_rule.m_ruleId << " MSG=[" << msg.m_message << "] DATA=[" << msg.m_data << "]\n";
    modsecurity::ModSecurityIntervention intervention{};
    intervention.status = 200;
    std::cout << "intervention=" << tx.intervention(&intervention) << " status=" << intervention.status << "\n";
    free(intervention.url); free(intervention.log);
}
int main(int argc, char** argv) {
    if(argc < 3) return 2;
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << "\n";
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "CONFIG=" << argv[1] << " LOAD=" << loaded << " ERROR=[" << rules.getParserError() << "]\n";
    if(loaded < 0) return 0;
    for(int i=2;i<argc;i++) run(engine, rules, argv[i]);
    if(std::strstr(argv[1], "main.conf")) {
        modsecurity::RulesSet reader;
        int n = reader.loadFromUri("/tmp/resource-measure/reader.conf");
        std::cout << "SECOND_RULESET LOAD=" << n << "\n";
        run(engine, reader, "/read");
        modsecurity::RulesSet unbound;
        std::cout << "UNBOUND_RULESET LOAD=" << unbound.loadFromUri("/tmp/resource-measure/unbound.conf") << "\n";
        run(engine, unbound, "/read");
        modsecurity::RulesSet app;
        std::cout << "OTHER_WEBAPP LOAD=" << app.loadFromUri("/tmp/resource-measure/app-reader.conf") << "\n";
        run(engine, app, "/read");
        modsecurity::ModSecurity fresh;
        std::cout << "FRESH_ENGINE\n";
        run(fresh, reader, "/read");
    }
}
