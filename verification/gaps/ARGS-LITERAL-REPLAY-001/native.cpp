#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>
int main() {
    modsecurity::ModSecurity engine;
    engine.setServerLogCb([](void *, const void *) {});
    std::cout << engine.whoAmI() << '\n';
    std::ifstream rf("rules.template");
    const std::string source((std::istreambuf_iterator<char>(rf)), {});
    std::ifstream targets("targets.txt");
    for (std::string target; std::getline(targets, target);) {
        auto rules = source;
        rules.replace(rules.find("TARGET"), 6, target);
        modsecurity::RulesSet set;
        if (set.load(rules.c_str()) < 0) return 2;
        std::ifstream cases("cases.tsv");
        for (std::string line; std::getline(cases, line);) {
            auto tab = line.find('\t');
            auto uri = line.substr(tab + 1);
            modsecurity::Transaction tx(&engine, &set, nullptr);
            int parsed = tx.processURI(uri.c_str(), "GET", "1.1");
            tx.addRequestHeader("Host", "garden.test");
            int headers = tx.processRequestHeaders();
            std::cout << target << '\t' << line.substr(0, tab) << "\tapi=" << parsed << ',' << headers;
            for (const auto &message : tx.m_rulesMessages) {
                std::cout << '\t' << message.m_message << ':' << message.m_data;
            }
            std::cout << '\n';
        }
    }
}
