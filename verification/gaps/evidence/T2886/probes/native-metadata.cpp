// Isolated public-API client for fixed inert metadata controls; no redirect is followed.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <cstdlib>
#include <iostream>
#include <string>
int main() {
    for (bool metadata : {false, true}) {
        modsecurity::ModSecurity engine;
        modsecurity::RulesSet rules;
        const std::string source =
            "SecRuleEngine On\n"
            "SecRuleUpdateActionById 288601 \"pass,redirect:'/fruit/pear'\"\n"
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:288601,phase:1,deny,status:418,log,msg:'fruit-%{TX.fruit}',logdata:'value=%{TX.fruit}',setvar:TX.fruit=pear," +
            std::string(metadata ? "tag:'tag-%{TX.fruit}',severity:NOTICE,rev:'7',ver:'fruit-v1'" : "tag:'control'") + "\"\n";
        if (rules.load(source.c_str(), "metadata-control") < 0) return 1;
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/fruit", "GET", "1.1");
        if (tx.processRequestHeaders() != 1) return 2;
        modsecurity::ModSecurityIntervention it{};
        it.status = 200;
        if (!tx.intervention(&it)) return 3;
        const bool intervention_ok = it.status == 418 && it.url && std::string(it.url) == "/fruit/pear";
        std::free(it.url);
        std::free(it.log);
        if (!intervention_ok || tx.m_rulesMessages.size() != 1) return 4;
        const auto &m = tx.m_rulesMessages.front();
        if (m.m_tags.empty()) return 7;
        std::cout << "metadata=" << metadata << ";severity=" << m.m_severity
            << ";rev=" << m.m_rule.m_rev << ";ver=" << m.m_rule.m_ver
            << ";msg=" << m.m_message << ";data=" << m.m_data
            << ";tag=" << m.m_tags.front() << ";disruptive=" << m.m_isDisruptive << '\n';
        if (m.m_severity != (metadata ? 5 : 0) || m.m_rule.m_rev != (metadata ? "7" : "")
            || m.m_rule.m_ver != (metadata ? "fruit-v1" : "") || !m.m_isDisruptive
            || m.m_message != "fruit-pear" || m.m_data != "value=pear"
            || m.m_tags.size() != 1 || m.m_tags.front() != (metadata ? "tag-pear" : "control")) return 5;
    }
    // Invalid empty message is a load-error control, not a silently dropped event.
    modsecurity::RulesSet invalid;
    if (invalid.load("SecRule REQUEST_METHOD \"@streq GET\" \"id:288601,phase:1,pass,msg:''\"") >= 0) return 6;
}
