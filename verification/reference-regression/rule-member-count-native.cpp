#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <iostream>

int main() {
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const char *source =
        "SecRuleEngine On\n"
        "SecRule &RULE:msg \"@eq 1\" \"id:7311,phase:1,pass,log,msg:'pear'\"\n"
        "SecRule &RULE:msg \"@eq 0\" \"id:7312,phase:1,pass,setvar:TX.msg_absent=1\"\n"
        "SecRule &RULE:rev \"@eq 0\" \"id:7313,phase:1,pass,setvar:TX.rev_absent=1\"\n"
        "SecRule &RULE:severity \"@eq 0\" \"id:7314,phase:1,pass,setvar:TX.sev_absent=1\"\n"
        "SecRule TX:msg_absent \"@streq 1\" \"id:7315,phase:1,pass,log,msg:'msg absent observed'\"\n"
        "SecRule TX:rev_absent \"@streq 1\" \"id:7316,phase:1,pass,log,msg:'rev absent observed'\"\n"
        "SecRule TX:sev_absent \"@streq 1\" \"id:7317,phase:1,pass,log,msg:'severity absent observed'\"\n";
    const int loaded = rules.load(source);
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) {
        std::cerr << rules.getParserError() << '\n';
        return 1;
    }
    for (int repeat = 0; repeat < 3; ++repeat) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
        tx.processURI("/fruit", "GET", "1.1");
        const int phase = tx.processRequestHeaders();
        std::cout << "run=" << repeat << " phase=" << phase << " ids=";
        for (const auto &message : tx.m_rulesMessages) {
            std::cout << message.m_rule.m_ruleId << ',';
        }
        std::cout << '\n';
    }
}
