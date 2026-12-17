#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
int main(int argc, char **argv) {
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    for(int i=1;i<argc;++i) {
        modsecurity::RulesSet rules;
        int result=rules.loadFromUri(argv[i]);
        std::cout << argv[i] << " result=" << result << " error=" << rules.getParserError() << '\n';
    }
}
