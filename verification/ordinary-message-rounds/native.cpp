// Public API only. No audit rendering, sinks, intervention calls or instrumentation.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
#include <string>
struct Host { unsigned count = 0; };
static void text_callback(void *opaque, const void *payload) {
    ++static_cast<Host *>(opaque)->count;
    std::cout << "TEXT " << std::quoted(static_cast<const char *>(payload)) << '\n';
}
static void rule_callback(void *opaque, const void *payload) {
    ++static_cast<Host *>(opaque)->count;
    const auto &m = *static_cast<const modsecurity::RuleMessage *>(payload);
    std::cout << "CALLBACK " << m.m_rule.m_ruleId << ' ' << m.getPhase()
              << ' ' << std::quoted(m.m_message) << ' ' << std::quoted(m.m_data) << '\n';
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    const bool text = std::string(argv[2]) == "default";
    if (text) engine.setServerLogCb(text_callback);
    else engine.setServerLogCb(rule_callback, modsecurity::RuleMessageLogProperty);
    std::cout << "RUNTIME " << engine.whoAmI() << " MODE " << argv[2] << '\n';
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri(argv[1]);
    std::cout << "LOAD " << (loaded >= 0) << '\n';
    if (loaded < 0) { std::cout << rules.getParserError(); return 1; }
    int index = 0;
    for (const char *method : {"GET", "OPTIONS", "OPTIONS", "GET"}) {
        Host host;
        modsecurity::Transaction tx(&engine, &rules, &host);
        std::cout << "TX " << index++ << ' ' << method << '\n';
        if (tx.processURI("/fruit", method, "1.1") != 1) return 3;
        tx.addRequestHeader("X-Fruit", " APPLE ");
        tx.addRequestHeader("X-Fruit", " PEAR ");
        for (int phase : {1, 2}) {
            const int result = phase == 1 ? tx.processRequestHeaders() : tx.processRequestBody();
            std::cout << "PHASE " << phase << " RESULT " << result << " CALLBACKS " << host.count
                      << " RETAINED " << tx.m_rulesMessages.size() << '\n';
            for (const auto &m : tx.m_rulesMessages)
                std::cout << "RETAIN " << m.m_rule.m_ruleId << ' ' << m.getPhase()
                          << ' ' << std::quoted(m.m_message) << ' ' << std::quoted(m.m_data) << '\n';
            if (result != 1) return 4;
        }
    }
}
