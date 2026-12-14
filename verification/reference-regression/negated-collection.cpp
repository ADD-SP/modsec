#include <iostream>
#include <string>

#include <modsecurity/intervention.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

int main() {
    modsecurity::ModSecurity engine;
    // Each operator has an unnegated positive control and a negated case.
    // Values are supplied as ordinary duplicate X headers; target exclusion
    // is never used, so the leading ! is the SecRule operator negation.
    for (const char* op : {"@contains foo", "!@contains foo", "@rx foo", "!@rx foo"}) {
        for (int scenario = 0; scenario != 5; ++scenario) {
            modsecurity::RulesSet rules;
            const std::string source =
                "SecRuleEngine On\nSecRule REQUEST_HEADERS:X \"" +
                std::string(op) + "\" \"id:1,phase:1,deny,status:403\"\n";
            if (rules.load(source.c_str()) < 0) {
                std::cerr << "rule load failed: " << rules.getParserError() << '\n';
                return 1;
            }
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
            tx.processURI("/", "GET", "1.1");
            if (scenario == 0) { // mixed, matching candidate first
                tx.addRequestHeader("X", "foo");
                tx.addRequestHeader("X", "bar");
            } else if (scenario == 1) { // mixed, nonmatching candidate first
                tx.addRequestHeader("X", "bar");
                tx.addRequestHeader("X", "foo");
            } else if (scenario == 2) { // all candidates match
                tx.addRequestHeader("X", "foo");
                tx.addRequestHeader("X", "food");
            } else if (scenario == 3) { // all candidates miss
                tx.addRequestHeader("X", "bar");
                tx.addRequestHeader("X", "baz");
            }
            // scenario 4 deliberately leaves X absent.
            tx.processRequestHeaders();
            modsecurity::ModSecurityIntervention intervention;
            modsecurity::intervention::clean(&intervention);
            const bool denied = tx.intervention(&intervention);
            std::cout << op << " scenario=" << scenario
                      << " denied=" << denied << '\n';
        }
    }
}
