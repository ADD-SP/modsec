#include <iostream>
#include <fstream>
#include <sstream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    engine.setServerLogCb([](void*, const void*) {});
    modsecurity::RulesSet rules;
    if (rules.loadFromUri(argv[1]) < 0) return 3;
    std::ifstream input(argv[2]); std::string uri;
    while (std::getline(input, uri)) {
        modsecurity::Transaction tx(&engine, &rules, "garden", nullptr);
        tx.processURI(uri.c_str(), "GET", "1.1");
        tx.addRequestHeader("Host", "garden.invalid");
        tx.processRequestHeaders();
        std::cout << uri;
        for (const auto &message : tx.m_rulesMessages) std::cout << "\t" << message.m_data;
        std::cout << "\n";
    }
}
