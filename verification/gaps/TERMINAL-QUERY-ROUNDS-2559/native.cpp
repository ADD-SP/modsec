#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
#include <iterator>
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    std::ifstream input(argv[1]);
    std::string source((std::istreambuf_iterator<char>(input)), {});
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    if (std::string(argv[2]) == "observer") engine.setServerLogCb([](void *, const void *record) {
        const auto &message = *static_cast<const modsecurity::RuleMessage *>(record);
        std::cout << "delivery|" << message.m_rule.m_ruleId << '|' << message.m_message << '|' << message.m_data << '\n';
    }, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    if (rules.load(source.c_str(), "terminal-garden") < 0) return 3;
    for (const char *uri : {"/garden?bloom=Azalea&bed=Moss", "/garden?bloom=azalea&bed=Moss", "/garden?bloom=Fern&bed=Moss", "/garden?bloom=Azalea&bed=Moss"}) {
        std::cout << "transaction|" << uri << '\n';
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI(uri, "Prune", "1.1");
        int headers = tx.processRequestHeaders();
        int body = tx.processRequestBody();
        int response_headers = tx.processResponseHeaders(200, "HTTP/1.1");
        int response_body = tx.processResponseBody();
        int logging = tx.processLogging();
        modsecurity::ModSecurityIntervention intervention{};
        std::cout << "phases|" << headers << '|' << body << '|' << response_headers << '|' << response_body << '|' << logging << '|' << tx.intervention(&intervention) << '\n';
        for (const auto &message : tx.m_rulesMessages)
            std::cout << "retained|" << message.m_rule.m_ruleId << '|' << message.m_message << '|' << message.m_data << '\n';
    }
}
