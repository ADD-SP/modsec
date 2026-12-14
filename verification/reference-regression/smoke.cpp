#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>

#include <iostream>
#include <fstream>

// Small in-process public-API probe. The full JSON fixture adapter builds on
// this transaction lifecycle; no server or network socket is involved.
int main() {
    modsecurity::ModSecurity engine;
    engine.setConnectorInformation("modsec-reference-regression/0.1");
    modsecurity::RulesSet rules;
    const char *path = "/tmp/modsec-reference-smoke.conf";
    std::ofstream file(path);
    file << "SecRuleEngine On\n"
        "SecRule REQUEST_URI \"@streq /deny\" "
        "\"id:9200001,phase:1,deny,status:403\"\n";
    file.close();
    if (!file || rules.loadFromUri(path) < 0) {
        std::cerr << "could not load smoke rules\n";
        return 2;
    }
    const auto run = [&](const char *method, bool denied) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        if (tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80) < 0 ||
            tx.processURI(method, "HTTP/1.1", "1.1") < 0 ||
            tx.addRequestHeader("Host", "localhost") < 0 ||
            tx.addRequestHeader("X-Method", method) < 0 ||
            tx.processRequestHeaders() < 0) return false;
        modsecurity::ModSecurityIntervention intervention{};
        const bool has_intervention = tx.intervention(&intervention);
        const bool matches = denied ? (has_intervention && intervention.status == 403)
                                    : !has_intervention;
        tx.processLogging();
        return matches;
    };
    if (!run("/example", false) || !run("/deny", true) || !run("/example", false)) {
        std::cerr << "unexpected reference API observation\n";
        return 1;
    }
    std::cout << "example=pass deny=status:403 example=pass\n";
    return 0;
}
