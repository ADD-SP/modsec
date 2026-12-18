// Offline v3.0.17 public-API observations. Tiny synthetic checksum strings only.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
#include <vector>
struct Case { std::string name, op, input; int status; };
int main() {
    modsecurity::ModSecurity engine;
    std::cout << "version\t" << engine.whoAmI() << '\n';
    const std::vector<Case> cases = {
        {"valid", "@verifyCC [0-9]{2}", "18", 409},
        {"invalid", "@verifyCC [0-9]{2}", "19", 200},
        {"overlap", "@verifyCC [0-9]{2}", "118", 409},
        {"empty-input", "@verifyCC .*", "", 200},
        {"single-zero", "@verifyCC .*", "0", 409},
        {"formatting", "@verifyCC .*", "0-x-0", 409},
        {"no-digits", "@verifyCC .*", "garden", 200},
        {"empty-pattern", "@verifyCC ", "18", -1},
        {"case", "@VeRiFyCc [0-9]{2}", "18", 409},
        {"negative", "!@verifyCC [0-9]{2}", "19", 409},
        {"groups", "@verifyCC (1)(8)", "18", 409},
    };
    bool okay = true;
    for (const auto &c : cases) {
        modsecurity::RulesSet rules;
        std::string source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"" + c.op + "\" \"id:276310,phase:1,deny,status:409,capture\"\n";
        int loaded = rules.load(source.c_str());
        if (loaded < 0) {
            std::cout << c.name << "\trejected\n";
            std::cerr << c.name << '\t' << rules.getParserError() << '\n';
            okay &= c.status == -1;
            continue;
        }
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        int uri = tx.processURI("/example", c.input.c_str(), "1.1");
        int rc = tx.processRequestHeaders();
        modsecurity::ModSecurityIntervention intervention{};
        intervention.status = 200;
        bool disruptive = tx.intervention(&intervention);
        std::cout << c.name << '\t' << loaded << '\t' << uri << '\t' << rc << '\t' << disruptive << '\t' << intervention.status << '\n';
        okay &= loaded >= 0 && intervention.status == c.status;
        free(intervention.url); free(intervention.log);
    }
    {
        modsecurity::RulesSet rules;
        const char *source = "SecRuleEngine On\n"
            "SecRule REQUEST_METHOD \"@verifyCC (1)(8)\" \"id:276312,phase:1,pass,capture\"\n"
            "SecRule TX:1 \"@rx .\" \"id:276313,phase:1,deny,status:412\"\n"
            "SecRule TX:0 \"@streq 18\" \"id:276314,phase:1,deny,status:411\"\n";
        int loaded = rules.load(source);
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/example", "118", "1.1");
        int rc = tx.processRequestHeaders();
        modsecurity::ModSecurityIntervention intervention{};
        intervention.status = 200;
        tx.intervention(&intervention);
        std::cout << "capture-only-zero\t" << loaded << '\t' << rc << '\t' << intervention.status << '\n';
        okay &= loaded >= 0 && intervention.status == 411;
        free(intervention.url); free(intervention.log);
    }
    for (const char *op : {"verifySSN", "verifyCPF", "verifySVNR"}) {
        modsecurity::RulesSet rules;
        std::string source = "SecRule REQUEST_METHOD \"@" + std::string(op) + " .*\" \"id:276311,phase:1,pass\"\n";
        int rc = rules.load(source.c_str());
        std::cout << "load-only-" << op << '\t' << rc << '\n';
        okay &= rc >= 0;
    }
    return okay ? 0 : 1;
}
