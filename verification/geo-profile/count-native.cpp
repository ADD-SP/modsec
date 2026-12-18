// Fresh-process public API replay: never configures a database or resolves names.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <cstdlib>
#include <iostream>
#include <string>
#include <vector>
int main() {
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    const std::vector<std::string> values{"linen", "", std::string("\xff\0cloth", 7)};
    const std::vector<std::string> targets{"&REQUEST_HEADERS:X-Textile", "&REQUEST_HEADERS:X-Missing", "&TX:missing", "REQUEST_HEADERS:X-Textile|&REQUEST_HEADERS:X-Missing", "&REQUEST_HEADERS:X-Textile|&REQUEST_HEADERS:X-Missing", "&REQUEST_HEADERS:/^X-Textile$/"};
    const std::vector<std::string> operands{"@geoLookup", "!@geoLookup", "@GeOlOoKuP   ", "@streq linen", "@streq wool", "@eq 0", "@eq 1"};
    for (size_t target = 0; target < targets.size(); ++target) {
    for (size_t op = 0; op < operands.size(); ++op) {
        std::string source = "SecRuleEngine On\nSecRule " + targets[target] + " \"" + operands[op] + "\" \"id:277801,phase:1,deny,status:409\"\n";
        modsecurity::RulesSet rules;
        int loaded = rules.load(source.c_str(), "geo-profile");
        std::cout << "load " << target << ' ' << op << ' ' << (loaded >= 0) << '\n';
        if (loaded < 0) { std::cerr << rules.getParserError(); return 1; }
        for (size_t input = 0; input <= values.size(); ++input) {
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            tx.processURI("/textile", "GET", "1.1");
            if (input < values.size()) tx.addRequestHeader("X-Textile", values[input]);
            int phase = tx.processRequestHeaders();
            modsecurity::ModSecurityIntervention intervention{};
            intervention.status = 200;
            bool disruptive = tx.intervention(&intervention);
            std::cout << "eval " << target << ' ' << op << ' ' << input << ' ' << phase << ' ' << disruptive << ' ' << intervention.status << '\n';
            free(intervention.url);
            free(intervention.log);
        }
    }
}
}
