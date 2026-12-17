#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
std::string hex(const std::string& value) {
    std::ostringstream out;
    for (unsigned char c : value) out << std::hex << std::setw(2) << std::setfill('0') << static_cast<unsigned>(c);
    return out.str();
}
int main(int argc, char** argv) {
    if (argc < 2) return 2;
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    for (int a=1; a<argc; ++a) {
        std::ifstream input(argv[a]); std::stringstream source; source << input.rdbuf();
        modsecurity::RulesSet rules;
        int loaded = rules.load(source.str().c_str());
        std::cout << "case=" << argv[a] << " load=" << loaded << '\n';
        if (loaded < 0) { std::cout << rules.getParserError() << '\n'; continue; }
        for (const char* method : {"GET", "POST", "GET"}) {
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            std::cout << "method=" << method << " uri=" << tx.processURI("/garden", method, "1.1")
                      << " phase1=" << tx.processRequestHeaders() << " phase2=" << tx.processRequestBody() << '\n';
            auto key = tx.m_variableResource.resolveFirst();
            std::cout << "resource-hex=";
            if (key) for (unsigned char c : *key) std::cout << std::hex << std::setw(2) << std::setfill('0') << static_cast<unsigned>(c);
            std::cout << std::dec << '\n';
            for (const auto& m : tx.m_rulesMessages)
                std::cout << "id=" << m.m_rule.m_ruleId << " msg-hex=" << hex(m.m_message) << " data-hex=" << hex(m.m_data) << '\n';
        }
    }
}
