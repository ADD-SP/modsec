// Benign, load-only whole-rule control using the public libmodsecurity API.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>

#include <iostream>
#include <string>

int main() {
    for (const char *selector : {
             "ARGS_GET:/^(apple|pear)$/",
             "ARGS_GET:'/^(apple|pear)$/'",
             "ARGS_GET:/^apple$/",
             "ARGS_GET:/^apple\\|pear$/",
             "ARGS_GET:/^[a|b]$/",
             "ARGS_GET:apple|ARGS_GET:pear",
         }) {
        const std::string rules =
            "SecRuleEngine On\nSecRule " + std::string(selector) +
            " \"@streq pear\" \"id:881001,phase:1,pass,nolog\"\n";
        modsecurity::RulesSet set;
        std::cout << selector << " => " << set.load(rules.c_str()) << '\n';
    }
}
