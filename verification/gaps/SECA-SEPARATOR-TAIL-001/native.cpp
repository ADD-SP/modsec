#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>

int main(int argc, char **argv) {
    if (argc != 3) {
        std::cerr << "usage: separator-tail <single-quoted-file> <double-quoted-file>\n";
        return 2;
    }
    modsecurity::RulesSet single;
    const int single_result = single.loadFromUri(argv[1]);
    std::cout << "single-quoted trailing file load=" << single_result;
    if (single_result < 0) std::cout << " error=" << single.getParserError();
    std::cout << '\n';

    modsecurity::RulesSet double_quoted;
    const int double_result = double_quoted.loadFromUri(argv[2]);
    std::cout << "double-quoted trailing file load=" << double_result;
    if (double_result < 0) std::cout << " error=" << double_quoted.getParserError();
    std::cout << '\n';
    return single_result < 0 || double_result >= 0;
}
