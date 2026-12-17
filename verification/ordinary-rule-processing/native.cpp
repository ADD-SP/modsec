// Public unmodified v3.0.17 API, synthetic in-memory garden rules only.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
static void log(void *, const void *payload) {
    const auto &m = *static_cast<const modsecurity::RuleMessage *>(payload);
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
SecRule REQUEST_METHOD "@streq GET" "id:254201,phase:1,pass,log,msg:'iris',tag:'garden'"
SecRule REQUEST_METHOD "@streq GET" "id:254202,phase:1,pass,log,msg:'fern'"
SecRule REQUEST_METHOD "@streq GET" "id:254203,phase:1,pass,log,msg:'lily',tag:'garden'"
SecRuleRemoveByTag garden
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
        std::cout << "result=" << result << '\n';
        for (const auto &m : tx.m_rulesMessages) {
            std::cout << "retained rule=" << m.m_rule.m_ruleId
                      << " msg=" << std::quoted(m.m_message) << '\n';
        }
        if (result != 1) return 3;
    }
}
