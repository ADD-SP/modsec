#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <iomanip>
#include <cstdlib>
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    std::cout << "runtime " << engine.whoAmI() << "\n";
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load " << loaded << " error " << std::quoted(rules.getParserError()) << "\n";
    if (loaded < 0) return 1;
    int index = 0;
    for (int members : {0,1,2,0,2,1}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "transaction " << index++ << " members " << members;
        std::cout << " uri_return " << tx.processURI("/fruit", "GET", "1.1");
        if (members > 0) std::cout << " header_return " << tx.addRequestHeader("X-Apple", "apple");
        if (members > 1) std::cout << " header_return " << tx.addRequestHeader("X-Pear", "pear");
        std::cout << " phase1_return " << tx.processRequestHeaders() << "\n";
        for (const auto &m : tx.m_rulesMessages)
            std::cout << "p1_message " << m.m_rule.m_ruleId << " " << std::quoted(m.m_message) << " " << std::quoted(m.m_data) << "\n";
        std::cout << "phase2_return " << tx.processRequestBody() << "\n";
        for (const auto &m : tx.m_rulesMessages)
            std::cout << "p2_retained " << m.m_rule.m_ruleId << " " << std::quoted(m.m_message) << " " << std::quoted(m.m_data) << "\n";
        modsecurity::ModSecurityIntervention intervention = {200,0,nullptr,nullptr,0};
        std::cout << "intervention " << tx.intervention(&intervention) << " status " << intervention.status << " disruptive " << intervention.disruptive << "\n";
        free(intervention.url); free(intervention.log);
    }
}
