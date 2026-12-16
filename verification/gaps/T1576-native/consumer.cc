#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
int main(int argc, char** argv) {
    modsecurity::ModSecurity engine;
    std::cout << "runtime=" << engine.whoAmI() << '\n';
    for (int i = 1; i < argc; ++i) {
        modsecurity::RulesSet rules;
        const int loaded = rules.loadFromUri(argv[i]);
        std::cout << "config=" << argv[i] << " load=" << loaded
                  << " error=" << std::quoted(rules.getParserError()) << '\n';
        if (loaded < 0) continue;
        for (int repeat = 1; repeat <= 2; ++repeat) {
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            const int connection = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
            const int uri = tx.processURI("/fruit", "GET", "1.1");
            const int headers = tx.processRequestHeaders();
            std::cout << "repeat=" << repeat << " connection=" << connection
                      << " uri=" << uri << " headers=" << headers
                      << " messages=" << tx.m_rulesMessages.size() << '\n';
            for (const auto& message : tx.m_rulesMessages) {
                std::cout << "id=" << message.m_rule.m_ruleId
                          << " msg=" << std::quoted(message.m_message)
                          << " data=" << std::quoted(message.m_data) << '\n';
            }
        }
    }
}
