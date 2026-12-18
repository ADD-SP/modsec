// Public unmodified v3.0.17 API, synthetic in-memory garden rules only.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
#include <fstream>
static void log(void *, const void *payload) {
    const auto &m = *static_cast<const modsecurity::RuleMessage *>(payload);
    std::cout << "log phase=" << m.getPhase() << " rule=" << m.m_rule.m_ruleId
              << " msg=" << std::quoted(m.m_message) << '\n';
}
int main(int argc, char **argv) {
    if (argc != 2) return 9;
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(log, modsecurity::RuleMessageLogProperty);
    std::cout << "runtime=" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    // Fixed benign relative path, only inside the script-created private scratch.
    std::ifstream input("rules.conf");
    std::string source((std::istreambuf_iterator<char>(input)), {});
    source = "SecDebugLog native.debug\nSecDebugLogLevel " + std::string(argv[1]) + "\n" + source;
    const int loaded = rules.load(source.c_str());
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) { std::cerr << rules.getParserError(); return 1; }
    unsigned index = 0;
    for (const auto *method : {"BLOOM", "DRIFT", "BLOOM"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "transaction=" << ++index << " method=" << method << '\n';
        if (tx.processConnection("127.0.0.1", 10000, "127.0.0.1", 80) != 1 ||
            tx.processURI(std::string(method) == "DRIFT" ? "/glade" : "/meadow", method, "1.1") != 1) return 2;
        const int result = tx.processRequestHeaders();
        std::cout << "body=" << tx.processRequestBody() << '\n';
        std::cout << "result=" << result << '\n';
        for (const auto &m : tx.m_rulesMessages) {
            std::cout << "retained rule=" << m.m_rule.m_ruleId
                      << " msg=" << std::quoted(m.m_message) << '\n';
        }
        if (result != 1) return 3;
    }
}
