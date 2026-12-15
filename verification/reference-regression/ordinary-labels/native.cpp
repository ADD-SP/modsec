#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <memory>
#include <string>
#include <fstream>
#include <sstream>
#include <filesystem>

int main() {
    const auto fixture = std::filesystem::path(__FILE__).parent_path() / "fixtures.rules";
    std::ifstream input(fixture, std::ios::binary);
    std::ostringstream bytes;
    bytes << input.rdbuf();
    if (!input || bytes.str().empty()) { std::cerr << "cannot read shared fixture: " << fixture << '\n'; return 1; }
    modsecurity::ModSecurity engine;
    engine.setConnectorInformation("ordinary-labels/1");
    modsecurity::RulesSet rules;
    if (rules.load(bytes.str().c_str()) < 0) { std::cerr << "rules rejected: " << rules.getParserError() << '\n'; return 2; }
    for (const char *uri : {"/fruit/apple", "/fruit/pear", "/fruit/apple"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        int connection = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        int request = connection < 0 ? connection : tx.processURI(uri, "GET", "1.1");
        int phase = request < 0 ? request : tx.processRequestHeaders();
        modsecurity::ModSecurityIntervention intervention{};
        const bool has_intervention = tx.intervention(&intervention);
        std::cout << "uri=" << uri << " connection=" << connection << " setup=" << request
                  << " phase_raw=" << phase << " intervention=" << has_intervention;
        if (has_intervention) std::cout << " status=" << intervention.status;
        std::cout << '\n';
        if (connection < 0 || request < 0 || phase < 0) return 3;
    }
    modsecurity::RulesSet rejected;
    const int reject = rejected.load("SecRuleEngine InvalidMode\n");
    if (reject >= 0) { std::cerr << "invalid rule unexpectedly accepted\n"; return 4; }
    std::cout << "reject-control=raw_load=" << reject << "; parser_error=" << rejected.getParserError() << "; transaction=not-created\n";
}
