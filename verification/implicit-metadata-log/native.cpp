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
    for (const char *actions : {"id:251401,accuracy:4,maturity:6,nolog", "id:251401,maturity:6,accuracy:4", "id:251401,accuracy:4", "id:251401,maturity:6", "id:251401,accuracy:'4',maturity:'6',nolog", "id:251401,accuracy:'4',maturity:'6'", "id:251401,nolog,accuracy:4,maturity:6", "id:251401,log,accuracy:4,maturity:6", "id:251401,accuracy:4,log", "id:251401,accuracy:'4',nolog", "id:251401", "id:251401,maturity:6,nolog", "id:251401,accuracy:4,maturity:'6'", "id:251401,accuracy:apple", "id:251401,accuracy:2147483648", "id:251401,accuracy:'4'"}) {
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
