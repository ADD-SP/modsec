// Isolated ordinary garden-label client, public unmodified v3.0.17 API only.
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
int main(int argc, char **argv) {
    if (argc == 2 && std::string(argv[1]) == "--version") {
        modsecurity::ModSecurity engine;
        std::cout << engine.whoAmI() << '\n';
        return 0;
    }
    if (argc != 3) return 2;
    std::ifstream input(argv[1]);
    std::string text((std::istreambuf_iterator<char>(input)), {});
    modsecurity::ModSecurity engine;
    engine.setServerLogCb([](void *, const void *) {});
    modsecurity::RulesSet rules;
    if (rules.load(text.c_str()) < 0) { std::cerr << rules.getParserError(); return 3; }
    std::ifstream uris(argv[2]);
    std::string uri;
    while (std::getline(uris, uri)) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI(uri.c_str(), "GET", "1.1");
        tx.addRequestHeader("Host", "garden.test");
        if (tx.processRequestHeaders() < 0) return 4;
        std::cout << "TX " << uri << '\n';
        for (const auto &message : tx.m_rulesMessages)
            std::cout << message.m_rule.m_ruleId << " " << message.m_data << '\n';
    }
}
