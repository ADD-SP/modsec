// Isolated config-loading probe using the unmodified public reference API.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <fstream>
#include <iostream>
#include <iterator>
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::ifstream input(argv[1]);
    std::string source((std::istreambuf_iterator<char>(input)), {});
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    int result = rules.load(source.c_str(), "numeric-framing");
    std::cout << "load=" << result << '\n';
    if (result < 0) std::cout << rules.getParserError() << '\n';
}
