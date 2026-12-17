// Public unmodified v3.0.17 API, synthetic in-memory garden rules only.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
#include <fstream>
static void diagnostics(const char *boundary) {
    std::ifstream file("garden.debug");
    static unsigned seen = 0;
    unsigned index = 0;
    std::string line;
    while (std::getline(file, line)) {
        if (index++ >= seen) std::cout << boundary << " " << line << '\n';
    }
    seen = index;
}
static void log(void *, const void *payload) {
    const auto &m = *static_cast<const modsecurity::RuleMessage *>(payload);
    diagnostics("at_log");
    std::cout << "log phase=" << m.getPhase() << " rule=" << m.m_rule.m_ruleId
              << " msg=" << std::quoted(m.m_message) << '\n';
}
int main() {
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(log, modsecurity::RuleMessageLogProperty);
    std::cout << "runtime=" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    // Fixed benign relative path, only inside the script-created private scratch.
    const char *source = R"(SecDebugLog garden.debug
SecDebugLogLevel 9
SecRuleEngine On
SecAuditEngine Off
SecRule REQUEST_METHOD "@streq GET" "id:255401,phase:1,pass,log,msg:'iris',tag:'garden'"
SecRule REQUEST_METHOD "@streq GET" "id:255402,phase:1,pass,log,msg:'fern'"
)"
#ifndef REDUCED
R"(SecRule REQUEST_METHOD "@streq GET" "id:255403,phase:1,pass,log,msg:'lily',tag:'garden'"
)"
#endif
R"(SecRuleRemoveByTag garden
)";
    const int loaded = rules.load(source);
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) { std::cerr << rules.getParserError(); return 1; }
    unsigned index = 0;
    for (const auto *method : {"GET", "POST", "GET"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "transaction=" << ++index << " method=" << method << '\n';
        if (tx.processConnection("127.0.0.1", 10000, "127.0.0.1", 80) != 1 ||
            tx.processURI("/garden", method, "1.1") != 1) return 2;
        const int result = tx.processRequestHeaders();
        diagnostics("at_finish");
        std::cout << "result=" << result << '\n';
        std::cout << "later_results=" << tx.processRequestBody() << ','
                  << tx.processResponseHeaders(200, "HTTP/1.1") << ','
                  << tx.processResponseBody() << ',' << tx.processLogging() << '\n';
        for (const auto &m : tx.m_rulesMessages) {
            std::cout << "retained rule=" << m.m_rule.m_ruleId
                      << " msg=" << std::quoted(m.m_message) << '\n';
        }
        if (result != 1) return 3;
    }
}
