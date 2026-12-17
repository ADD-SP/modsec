#include <fstream>
#include <iostream>
#include <memory>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include "src/operators/operator.h"

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    std::cout << "runtime=" << engine.whoAmI() << "\n";
    std::ifstream input(argv[1]);
    std::string text;
    while (std::getline(input, text)) {
        const std::string rule = "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Label \"@ipMatch " +
            text + "\" \"id:854411,phase:1,pass,log,msg:'prefix'\"\n";
        modsecurity::RulesSet rules;
        auto op = std::unique_ptr<modsecurity::operators::Operator>(
            modsecurity::operators::Operator::instantiate("ipMatch", text));
        if (!op) return 3;
        std::string error;
        const bool initialized = op->init("", &error);
        std::cout << text << "\tcomponent=" << initialized
                  << "\tpublic=" << (rules.load(rule.c_str()) >= 0) << "\n";
    }
}
