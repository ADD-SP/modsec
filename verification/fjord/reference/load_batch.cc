// Offline rule-loader probe against the installed public ModSecurity C++ API.
// Input is NUL-delimited complete SecLang documents; output is one result per document.
#include <iostream>
#include <string>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"

int main() {
    modsecurity::ModSecurity engine;
    std::string rules;
    while (std::getline(std::cin, rules, '\0')) {
        modsecurity::RulesSet config;
        const int errors = config.load(rules.c_str());
        std::cout << (errors >= 0 ? "ACCEPT" : "REJECT") << '\n';
    }
}
