#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
int main(int argc, char** argv) {
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri(argv[1]);
    std::cout << loaded << "|" << rules.getParserError() << "\n";
    return loaded < 0 ? 1 : 0;
}
