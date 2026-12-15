#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <cstdio>
#include <string>

int main() {
    const char *fields[] = {"msg", "logdata"};
    const char *texts[] = {"fruit %{DURATION}", "%{DURATION.apple}",
        "%{DURATION:apple}", "literal TX:fruit"};
    for (const char *field : fields) {
        for (const char *text : texts) {
            modsecurity::ModSecurity engine;
            modsecurity::RulesSet rules;
            const std::string source =
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9981,phase:1,pass," +
                std::string(field) + ":'" + text + "'\"\n";
            const int result = rules.load(source.c_str());
            std::printf("%s | %s | %s | rc=%d\n", field, text,
                result == 1 ? "accepted" : "rejected", result);
        }
    }
}
