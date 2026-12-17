#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
int main() {
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << "\n";
    for (const auto &directive : {"SecAction", "SecRule REQUEST_METHOD \"@streq GET\""}) {
    for (const auto &actions : {"id:pear,phase:1,pass,log,msg:'fruit'", "id:71001,phase:,pass,log,msg:'fruit'", "id:71001,phase:1,pass,log,msg:'fruit'", "id:pear,phase:1,pass,log,msg:", "id:71001,status:,phase:1,pass,log", "id:71001,phase:1,pass,log,msg:", "id:pear,phase:,pass,log"}) {
        modsecurity::RulesSet rules;
        std::string input = std::string(directive) + " \"" + actions + "\"\n";
        auto result = rules.load(input.c_str(), "fruit-label");
        std::cout << "INPUT " << input << "RESULT " << result << "\nERROR " << rules.getParserError() << "\n";
    }
    }
}
