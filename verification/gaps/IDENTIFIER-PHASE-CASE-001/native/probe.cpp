#include <fstream>
#include <iomanip>
#include <iostream>
#include <iterator>
#include <string>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"
#include "modsecurity/rule_message.h"

void snapshot(modsecurity::Transaction &tx, const char *stage, int result) {
    std::cout << "stage=" << stage << " result=" << result
              << " messages=" << tx.m_rulesMessages.size() << "\n";
    for (const auto &m : tx.m_rulesMessages) {
        std::cout << "id=" << m.m_rule.m_ruleId
                  << " phase=" << m.getPhase()
                  << " msg=" << std::quoted(m.m_message)
                  << " data=" << std::quoted(m.m_data) << "\n";
    }
}
int main(int argc, char **argv) {
    if (argc != 3 && argc != 4) return 64;
    const std::string mode=argv[1], path=argv[2];
    std::ifstream file(path, std::ios::binary);
    if (!file) return 65;
    std::string text((std::istreambuf_iterator<char>(file)), {});
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << "runtime=" << engine.whoAmI() << "\nmode=" << mode
              << " input=" << path << "\n";
    int loaded;
    if (mode=="text") loaded=rules.load(text.c_str());
    else if (mode=="labeled") loaded=rules.load(text.c_str(), "fruit-label.conf");
    else if (mode=="file") loaded=rules.loadFromUri(path.c_str());
    else if (mode=="ordered" && argc==4) {
        loaded=rules.load(text.c_str(), "fruit-A.conf");
        std::cout << "first_load=" << loaded << "\n";
        if (loaded>=0) {
            std::ifstream second(argv[3], std::ios::binary);
            if (!second) return 65;
            std::string b((std::istreambuf_iterator<char>(second)), {});
            loaded=rules.load(b.c_str(), "fruit-B.conf");
        }
    }
    else return 66;
    std::cout << "load=" << loaded << " error=" << std::quoted(rules.getParserError()) << "\n";
    if (loaded < 0) return 0;
    for (const char *method : {"POST", "GET"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "fresh_method=" << method << "\n";
        std::cout << "uri_result=" << tx.processURI("/fruit", method, "1.1") << "\n";
        snapshot(tx,"headers",tx.processRequestHeaders());
        snapshot(tx,"body",tx.processRequestBody());
    }
}
