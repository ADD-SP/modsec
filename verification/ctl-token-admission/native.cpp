// Offline public-API adapter; rule text is read unchanged from a local file.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::ifstream input(argv[1]);
    if (!input) return 2;
    const std::string text((std::istreambuf_iterator<char>(input)), {});
    modsecurity::ModSecurity engine;
    std::cout << "version=" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    const int loaded = rules.load(text.c_str());
    std::cout << "accepted=" << (loaded >= 0) << "\nerror=" << rules.getParserError() << '\n';
    if (loaded < 0) return 0;
    for (const char *method : {"GET", "POST", "GET"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/fruit", method, "1.1");
        const int result = tx.processRequestHeaders();
        modsecurity::ModSecurityIntervention intervention{};
        const bool intervened = tx.intervention(&intervention);
        std::cout << "method=" << method << " result=" << result
                  << " intervention=" << intervened << " status=" << intervention.status << " messages=";
        for (const auto &message : tx.m_rulesMessages) std::cout << message.m_rule.m_ruleId << ',';
        std::cout << '\n';
        free(intervention.url);
        free(intervention.log);
    }
}
