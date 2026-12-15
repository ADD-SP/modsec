#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>

int main() {
    modsecurity::ModSecurity engine;
    for (const std::string &default_action : {
             std::string{},
             std::string{"SecDefaultAction \"phase:1,pass,tag:'fruit:apple'\"\n"}}) {
        const std::string config =
            "SecRuleEngine On\n"
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7410,phase:1,msg:'early plum',tag:'fruit:pear'\"\n" +
            default_action;
        modsecurity::RulesSet rules;
        const int loaded = rules.load(config.c_str(), "early-implicit-action");
        std::cout << "default=" << (default_action.empty() ? "absent" : "present")
                  << " load=" << loaded << " error=" << rules.m_parserError.str() << "\n";
        if (loaded < 0) continue;
        for (const auto method : {"GET", "POST", "GET"}) {
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            tx.processURI("/", method, "1.1");
            tx.processRequestHeaders();
            std::cout << "method=" << method << " records=" << tx.m_rulesMessages.size();
            for (const auto &message : tx.m_rulesMessages) {
                std::cout << " id=" << message.m_rule.m_ruleId << " msg=" << message.m_message << " tags=";
                for (const auto &tag : message.m_tags) std::cout << '[' << tag << ']';
            }
            std::cout << "\n";
        }
    }
}
