#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    std::cout << "VERSION=" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    if (rules.loadFromUri(argv[1]) < 0) { std::cerr << rules.m_parserError.str(); return 3; }
    std::cout << "LOAD=ok\n";
    std::ifstream input(argv[2]); std::string row;
    while (std::getline(input, row)) {
        std::vector<std::string> f; std::stringstream stream(row); std::string item;
        while (std::getline(stream, item, '\t')) f.push_back(item);
        if (f.at(0).rfind("host_", 0) == 0) { std::cout << "SKIP=" << f[0] << " Rust host-only control\n"; continue; }
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "CASE " << f[0] << " input=" << f[1] << " method=" << f[2] << '\n';
        std::cout << "URI=" << tx.processURI("/labels", f[2].c_str(), f[1].c_str()) << '\n';
        std::cout << "P1=" << tx.processRequestHeaders() << '\n';
        for (auto key : {"protocol", "line"}) {
            auto value = tx.m_collections.m_tx_collection->resolveFirst(key);
            std::cout << "TX." << key << "=" << (value ? *value : "<missing>") << '\n';
        }
        std::cout << "P2=" << tx.processRequestBody() << '\n';
        for (const auto &m : tx.m_rulesMessages) {
            std::cout << "RULE=" << m.m_rule.m_ruleId << " MSG=" << m.m_message << " DATA=" << m.m_data << '\n';
        }
    }
}
