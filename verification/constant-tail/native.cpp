#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <iostream>
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load=" << (loaded >= 0) << '\n';
    if (loaded < 0) { std::cerr << rules.m_parserError.str(); return 0; }
    for (const char *method : {"GET", "POST", "GET"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        tx.processURI("/marigold", method, "1.1");
        tx.addRequestHeader("Host", "synthetic.local");
        std::cout << "method=" << method << '\n';
        for (int phase : {1, 2}) {
            int rc = phase == 1 ? tx.processRequestHeaders() : tx.processRequestBody();
            modsecurity::ModSecurityIntervention intervention{};
            bool active = tx.intervention(&intervention);
            std::cout << "phase=" << phase << " rc=" << rc << " intervention=" << active << '\n';
            modsecurity::intervention::free(&intervention);
        }
        for (const auto &m : tx.m_rulesMessages)
            std::cout << "message=" << m.m_rule.m_ruleId << ':' << m.m_message << '\n';
    }
}
