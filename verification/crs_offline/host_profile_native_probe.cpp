#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load_result=" << loaded << "\n";
    if (loaded < 0) std::cout << "first_rejection=" << rules.m_parserError.str() << "\n";
    return loaded < 0 ? 1 : 0;
}
