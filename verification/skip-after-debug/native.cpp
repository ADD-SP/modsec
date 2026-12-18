// Fresh ordinary public-API client; local synthetic inputs only.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
int main(int argc, char **argv) {
    if (argc != 2) return 1;
    modsecurity::ModSecurity engine;
    std::cout << "runtime=" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) { std::cerr << rules.getParserError(); return 2; }
    unsigned index = 0;
    for (const char *method : {"GET", "POST", "HEAD", "GET"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "transaction=" << ++index << " method=" << method << '\n';
        if (tx.processConnection("127.0.0.1", 10000, "127.0.0.1", 80) != 1 ||
            tx.processURI("/garden", method, "1.1") != 1) return 3;
        const int result = tx.processRequestHeaders();
        std::cout << "result=" << result << '\n';
        for (const auto &message : tx.m_rulesMessages)
            std::cout << "retained rule=" << message.m_rule.m_ruleId
                      << " msg=" << std::quoted(message.m_message) << '\n';
        if (result != 1) return 4;
    }
}
