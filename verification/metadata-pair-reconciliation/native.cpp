#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <modsecurity/rule_message.h>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <iterator>

static void log_message(void *, const void *message) {
    auto *record = static_cast<const modsecurity::RuleMessage *>(message);
    if (record) {
        std::cout << "message id=" << record->m_rule.m_ruleId
                  << " text=" << record->m_message
                  << " accuracy=" << record->m_rule.m_accuracy
                  << " maturity=" << record->m_rule.m_maturity
                  << " severity=" << record->m_severity
                  << " data=" << record->m_data << '\n';
    }
}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::ifstream input(argv[1]);
    if (!input) return 2;
    std::string source((std::istreambuf_iterator<char>(input)), {});
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    engine.setServerLogCb(log_message, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    int loaded = rules.load(source.c_str(), "pair");
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) {
        std::cout << rules.getParserError() << '\n';
        return 0;
    }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processURI("/x", "GET", "1.1");
    int headers = tx.processRequestHeaders();
    modsecurity::ModSecurityIntervention intervention{};
    int hit = tx.intervention(&intervention);
    std::cout << "headers=" << headers << " intervention=" << hit
              << " status=" << intervention.status << '\n';
    free(intervention.url);
    free(intervention.log);
}
