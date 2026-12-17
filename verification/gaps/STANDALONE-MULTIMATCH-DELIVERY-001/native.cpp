// Fresh public-API client for the ordinary garden comparison; no file log sink.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>

static void row(const char *channel, const modsecurity::RuleMessage &m) {
    std::cout << channel << '|' << m.m_rule.m_ruleId << '|' << m.m_message << '|' << m.m_data << '\n';
}
static void delivery(void *, const void *message) {
    row("delivery", *static_cast<const modsecurity::RuleMessage *>(message));
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    std::ifstream input(argv[1]);
    std::ostringstream source;
    source << input.rdbuf();
    modsecurity::ModSecurity engine;
    if (std::string(argv[2]) == "observer")
        engine.setServerLogCb(delivery, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    if (rules.load(source.str().c_str()) < 0) return 3;
    std::cout << "version|" << engine.whoAmI() << '\n';
    for (const char *uri : {"/garden?bloom=Azalea", "/garden?bloom=azalea", "/garden?bed=Moss", "/garden?bloom=Azalea"}) {
        std::cout << "input|" << uri << '\n';
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        if (tx.processURI(uri, "Prune", "1.1") != 1) return 4;
        const int headers = tx.processRequestHeaders();
        const int body = tx.processRequestBody();
        const int responseHeaders = tx.processResponseHeaders(200, "HTTP/1.1");
        const int responseBody = tx.processResponseBody();
        const int logging = tx.processLogging();
        modsecurity::ModSecurityIntervention intervention{};
        const bool disrupted = tx.intervention(&intervention);
        std::cout << "phases|" << headers << '|' << body << '|' << responseHeaders << '|' << responseBody << '|' << logging << "|intervention|" << disrupted << '\n';
        for (const auto &message : tx.m_rulesMessages) row("retained", message);
    }
}
