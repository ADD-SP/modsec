// Offline synthetic public-API admission and ordinary pass/log observations.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <string>
static void log_message(void *, const void *message) {
    std::cout << "log=" << static_cast<const char *>(message) << '\n';
}
int main() {
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    engine.setServerLogCb(log_message);
    for (const char *actions : {"id:248701", "id:248701,msg:'apple'", "id:248701,tag:'pear'", "id:248701,rev:'plum'", "id:248701,severity:NOTICE", "id:248701,ver:'mango'", "id:248701,logdata:'peach'", "id:248701,maturity:1,accuracy:2", "id:248701,msg:'apple',tag:'pear',rev:'plum',ver:'mango',logdata:'peach',severity:NOTICE,maturity:'1',accuracy:'2'", "id:248701,fruit:apple", "msg:'apple'", "id:0,msg:'apple'"}) {
        for (const char *defaults : {"", "SecDefaultAction \"phase:1,pass,log\"\n", "SecDefaultAction \"phase:1,pass,nolog\"\n", "SecDefaultAction \"phase:2,pass,log\"\n"}) {
            for (bool later : {false, true}) {
            std::string source = std::string("SecRuleEngine On\nSecAuditEngine Off\n") + (later ? "" : defaults) +
                "SecRule REQUEST_METHOD \"@streq GET\" \"" + actions + "\"\n" + (later ? defaults : "");
            modsecurity::RulesSet rules;
            int loaded = rules.load(source.c_str(), "fruit-metadata");
            std::cout << "actions=" << actions << " later=" << later << " default=" << defaults << " load=" << loaded << '\n';
            if (loaded < 0) { std::cout << rules.getParserError() << '\n'; continue; }
            for (const char *method : {"GET", "POST", "GET"}) {
                modsecurity::Transaction tx(&engine, &rules, nullptr);
                tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
                tx.processURI("/fruit", method, "1.1");
                std::cout << "method=" << method << '\n';
                int result = tx.processRequestHeaders();
                modsecurity::ModSecurityIntervention intervention{};
                bool hit = tx.intervention(&intervention);
                std::cout << "headers=" << result << " intervention=" << hit << '\n';
            }
            }
        }
    }
}
