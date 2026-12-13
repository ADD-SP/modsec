// Minimal public-API acceptance and host-effect check against installed v3.0.17.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <cassert>
#include <fstream>
#include <string>

int main() {
    const std::string path = "/tmp/juniper-reference.rules";
    {
        std::ofstream out(path);
        out << "SecRuleEngine On\n"
            << "SecRule REQUEST_METHOD \"@streq GET\" "
            << "\"id:190001,phase:1,deny,status:403,log\"\n";
    }
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    assert(rules.loadFromUri(path.c_str()) >= 0);
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    assert(tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80) == 1);
    assert(tx.processURI("/", "HTTP/1.1", "1.1") == 1);
    assert(tx.addRequestHeader("Host", "localhost") == 1);
    assert(tx.processRequestHeaders() == 1);
    modsecurity::ModSecurityIntervention intervention{};
    assert(tx.intervention(&intervention));
    assert(intervention.status == 403);
    tx.processLogging();
    modsecurity::RulesSet rejected;
    {
        std::ofstream out(path);
        out << "SecRule REQUEST_METHOD \"@notARealOperator x\" "
            << "\"id:190002,phase:1,pass,log\"\n";
    }
    assert(rejected.loadFromUri(path.c_str()) < 0);
}
