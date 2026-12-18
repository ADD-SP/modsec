// Finite inert garden transactions through unmodified v3.0.17 public APIs.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <string>
int main(int argc, char **argv) {
    modsecurity::ModSecurity engine;
    if (argc == 2 && std::string(argv[1]) == "--version") {
        std::cout << engine.whoAmI() << '\n';
        return 0;
    }
    if (argc != 3) return 2;
    engine.setServerLogCb([](void *, const void *) {}, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    if (rules.loadFromUri(argv[1]) < 0) { std::cerr << rules.m_parserError.str(); return 3; }
    std::ifstream inputs(argv[2]);
    std::string uri;
    while (std::getline(inputs, uri)) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        if (tx.processURI(uri.c_str(), "GET", "1.1") != 1) return 4;
        tx.addRequestHeader("Host", "garden.test");
        if (tx.processRequestHeaders() != 1) return 5;
        if (tx.processRequestBody() != 1) return 6;
        std::cout << uri << '\n';
        for (const auto &m : tx.m_rulesMessages)
            std::cout << m.m_rule.m_ruleId << '|' << m.m_data << '\n';
    }
}
