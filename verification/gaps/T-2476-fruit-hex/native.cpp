#include <iostream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>

int main() {
    modsecurity::ModSecurity engine;
    std::cout << "VERSION\t" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    const char *source = "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@rx ^.*$\" \"id:247601,phase:1,pass,log,msg:'fruit pair',t:none,t:hexDecode,t:hexEncode,logdata:'%{MATCHED_VAR}'\"\n";
    int loaded = rules.load(source);
    std::cout << "LOAD\t" << loaded << '\n';
    if (loaded < 0) { std::cerr << rules.getParserError(); return 1; }
    for (const char *label : {"apple", "pear", "plum", "guava", "APPLE", "PEAR", "PLUM", "GUAVA", "6170706c65", "6170706C65", "6170706c65f", "4x", "", "a"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        int connection = tx.processConnection("127.0.0.1", 12000, "127.0.0.1", 8080);
        int uri = tx.processURI("/fruit", "GET", "1.1");
        tx.addRequestHeader("X-Fruit", label);
        int phase = tx.processRequestHeaders();
        std::cout << "CASE\t" << label << "\t" << connection << "\t" << uri << "\t" << phase << "\t" << tx.m_rulesMessages.size();
        for (const auto &message : tx.m_rulesMessages) {
            std::cout << "\t" << message.m_rule.m_ruleId << "\t" << message.m_message << "\t" << message.m_data;
        }
        std::cout << '\n';
    }
}
