#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
int main(int argc, char **argv) {
    if (argc < 2) return 2;
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    engine.setServerLogCb([](void *, const void *) {});
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) { std::cerr << rules.getParserError(); return 1; }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    tx.processURI("/fruit", "GET", "1.1");
    std::string value = argc > 2 && std::string(argv[2]) == "bytes"
        ? std::string("\xff%{TX.fruit}\0", 13) : "%{TX.fruit}";
    tx.addRequestHeader("X-Fruit", value);
    std::cout << "phase1=" << tx.processRequestHeaders() << '\n';
    for (const auto &m : tx.m_rulesMessages) {
        std::cout << m.m_rule.m_ruleId << " msg=" << std::quoted(m.m_message)
                  << " data=" << std::quoted(m.m_data);
        for (const auto &tag : m.m_tags) std::cout << " tag=" << std::quoted(tag);
        std::cout << '\n';
    }
}
