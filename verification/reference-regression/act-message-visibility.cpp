#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>

#include <iostream>
#include <string>

int main() {
    modsecurity::ModSecurity engine;
    for (const auto &[label, rules] : {
             std::pair{"original", "SecRuleEngine On\n"
                                  "SecAction \"id:9001,phase:1,pass,log,msg:'logged label',tag:'alpha',tag:'beta'\"\n"
                                  "SecAction \"id:9002,phase:1,pass,nolog,msg:'hidden label',tag:'hidden'\"\n"
                                  "SecAction \"id:9003,phase:1,pass,tag:'default tag'\"\n"
                                  "SecAction \"id:9004,phase:1,pass,msg:'default string label'\"\n"},
             std::pair{"minimal", "SecRuleEngine On\nSecAction \"id:9003,phase:1,pass,tag:'fruit:red'\"\n"},
             std::pair{"nonempty-msg-no-log", "SecRuleEngine On\nSecAction \"id:9005,phase:1,pass,msg:'fruit label',tag:'fruit:yellow'\"\n"},
             std::pair{"explicit-log", "SecRuleEngine On\nSecAction \"id:9006,phase:1,pass,log,tag:'fruit:green'\"\n"},
             std::pair{"default-log", "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,log\"\nSecAction \"id:9008,phase:1,pass,tag:'fruit:blue'\"\n"},
             std::pair{"empty-msg", "SecRuleEngine On\nSecAction \"id:9007,phase:1,pass,msg:'',tag:'fruit:empty'\"\n"}}) {
        modsecurity::RulesSet set;
        const int loaded = set.load(rules);
        std::cout << label << " load=" << loaded;
        if (loaded < 0) {
            std::cout << " parser_error=" << set.getParserError();
        }
        if (loaded > 0) {
            modsecurity::Transaction tx(&engine, &set, nullptr);
            const int uri = tx.processURI("/probe", "GET", "1.1");
            const int headers = tx.processRequestHeaders();
            std::cout << " uri=" << uri << " headers=" << headers
                      << " messages=" << tx.m_rulesMessages.size();
            for (const auto &message : tx.m_rulesMessages) {
                std::cout << " [msg=" << message.m_message
                          << " tags=" << message.m_tags.size() << ']';
            }
        }
        std::cout << '\n';
    }
}
