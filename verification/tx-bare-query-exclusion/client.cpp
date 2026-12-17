#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    if (std::string(argv[1]) == "--version") {
        modsecurity::ModSecurity version;
        std::cout << version.whoAmI() << '\n'; return 0;
    }
    std::ifstream file(argv[1]);
    std::ostringstream text; text << file.rdbuf();
    modsecurity::ModSecurity engine;
    engine.setServerLogCb([](void *, const void *data) {
        const auto &m = *static_cast<const modsecurity::RuleMessage *>(data);
        std::cout << "callback " << m.m_rule.m_ruleId << ' ' << std::quoted(m.m_message) << ' ' << std::quoted(m.m_data) << '\n';
    }, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    if (rules.load(text.str().c_str()) < 0) {
        std::cout << "rejected " << rules.getParserError() << '\n'; return 0;
    }
    std::cout << "accepted\n";
    for (const char *method : {"POST", "GET", "POST", "GET"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "transaction " << method << '\n';
        if (tx.processURI("/fruit?plum=peach&plum=plum", method, "HTTP/1.1") != 1) return 3;
        if (tx.processRequestHeaders() != 1) return 4;
        if (tx.processLogging() != 1) return 5;
        modsecurity::ModSecurityIntervention intervention{};
        bool stopped = tx.intervention(&intervention);
        free(intervention.url); free(intervention.log);
        if (stopped) return 6;
        for (const auto &m : tx.m_rulesMessages)
            std::cout << m.m_rule.m_ruleId << ' ' << std::quoted(m.m_message) << ' ' << std::quoted(m.m_data) << '\n';
    }
}
