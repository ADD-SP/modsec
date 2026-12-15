#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
using namespace modsecurity;
static void run(const char *target) {
    ModSecurity engine;
    RulesSet ruleset;
    const std::string source =
        "SecRuleEngine On\n"
        "SecRule ARGS:keyI \"@streq value\" \"id:1001,phase:1,deny,status:453,chain\"\n"
        "SecRule ARGS:keyII \"@streq other_value\" \"chain\"\n"
        "SecRule " + std::string(target) + " \"@rx .\" \"id:1003\"\n";
    const int loaded = ruleset.load(source.c_str(), "plural-key-probe");
    Transaction transaction(&engine, &ruleset, nullptr);
    transaction.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
    transaction.processURI("/?keyI=value&keyII=other_value", "GET", "1.1");
    transaction.addRequestHeader("Host", "localhost");
    transaction.processRequestHeaders();
    ModSecurityIntervention intervention{};
    std::cout << target << " load=" << loaded
              << " intervention=" << transaction.intervention(&intervention)
              << " status=" << intervention.status << '\n';
}
int main() {
    run("MATCHED_VARS:ARGS:keyI");
    run("MATCHED_VARS:ARGS:keyII");
    run("MATCHED_VARS_NAMES:ARGS:keyI");
    run("MATCHED_VARS_NAMES:ARGS:missing");
    run("MATCHED_VARS_NAMES:args:KEYI");
}
