// Minimal public-API acceptance and host-effect check against installed v3.0.17.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <cassert>
#include <fstream>
#include <string>

int main(int argc, char **argv) {
    const std::string path = "/tmp/juniper-reference.rules";
    const bool external_rules = argc >= 2;
    const int expected_status = argc >= 3 ? std::stoi(argv[2]) : 403;
    const std::string uri = argc >= 4 ? argv[3] : "/";
    const std::string method = argc >= 5 ? argv[4] : "GET";
    if (!external_rules) {
        std::ofstream out(path);
        out << "SecRuleEngine On\n"
            << "SecRule REQUEST_METHOD \"@streq GET\" "
            << "\"id:190001,phase:1,deny,status:403,log\"\n";
    }
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const char *rule_path = external_rules ? argv[1] : path.c_str();
    assert(rules.loadFromUri(rule_path) >= 0);
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    assert(tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80) == 1);
    assert(tx.processURI(uri.c_str(), method.c_str(), "1.1") == 1);
    assert(tx.addRequestHeader("Host", "localhost") == 1);
    assert(tx.processRequestHeaders() == 1);
    modsecurity::ModSecurityIntervention intervention{};
    const bool intervened = tx.intervention(&intervention);
    if (external_rules) {
        assert(intervened == (expected_status != 0));
        if (intervened) {
            assert(intervention.status == expected_status);
        }
    } else {
        assert(intervened);
        assert(intervention.status == 403);
    }
    tx.processLogging();
    modsecurity::RulesSet rejected;
    {
        std::ofstream out(path);
        out << "SecDefinitelyNotARealDirective On\n";
    }
    assert(rejected.loadFromUri(path.c_str()) < 0);
}
