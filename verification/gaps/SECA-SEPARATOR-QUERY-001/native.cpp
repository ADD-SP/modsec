#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>

int main() {
    modsecurity::ModSecurity engine;
    for (const char *separator : {":", "':'", "\":\"", "':' trailing"}) {
        modsecurity::RulesSet rules;
        std::string config = std::string("SecRuleEngine On\nSecArgumentSeparator ") + separator +
            "\nSecRule ARGS_GET:fruit \"@streq apple\" \"id:789001,phase:1,deny,status:451\"\n";
        int loaded = rules.load(config.c_str());
        std::cout << "separator=" << separator << " load=" << loaded;
        if (loaded < 0) { std::cout << " error=" << rules.getParserError() << '\n'; continue; }
        for (const char *uri : {"/?fruit=pear:fruit=apple", "/?fruit=pear:fruit=banana", "/?fruit=pear&fruit=apple"}) {
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            tx.processURI(uri, "GET", "1.1");
            tx.processRequestHeaders();
            modsecurity::ModSecurityIntervention intervention{};
            int result = tx.intervention(&intervention);
            std::cout << " uri=" << uri << " intervention=" << result;
            if (result == 1) std::cout << " status=" << intervention.status;
            std::cout << '\n';
        }
    }
    for (const char *separator : {"''", "'::'"}) {
        modsecurity::RulesSet rules;
        std::string config = std::string("SecRuleEngine On\nSecArgumentSeparator ") + separator + '\n';
        std::cout << "separator=" << separator << " load=" << rules.load(config.c_str());
        if (!rules.getParserError().empty()) std::cout << " error=" << rules.getParserError();
        std::cout << '\n';
    }
}
