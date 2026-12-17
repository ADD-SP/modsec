#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
static void logcb(void*, const void *p) {
    const auto &m = *static_cast<const modsecurity::RuleMessage*>(p);
    std::cout << "REF=" << m.m_reference << "\nMATCH=" << m.m_match
              << "\nLOG=" << m.errorLog() << '\n';
}
int main(int argc, char**argv) {
    modsecurity::ModSecurity ms;
    std::cout << ms.whoAmI() << '\n';
    ms.setServerLogCb(logcb, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rs;
    const std::string rule = "SecRuleEngine On\nSecRule "
        + std::string(argc > 2 ? argv[2] : "ARGS_GET:fruit")
        + " \"@contains pear\" \"id:246701,phase:1,pass,log,t:none,msg:'fruit label'\"\n";
    std::cout << "RULE=" << rule;
    const int load = rs.load(rule.c_str());
    std::cout << "LOAD=" << load << " ERROR=" << rs.getParserError() << '\n';
    if (load < 0 || argc < 2) return 1;
    modsecurity::Transaction tx(&ms, &rs, nullptr);
    std::cout << "URI=" << argv[1] << '\n';
    const int uri = tx.processURI(argv[1], argc > 3 ? argv[3] : "GET", "1.1");
    const int headers = tx.processRequestHeaders();
    std::cout << "RET=" << uri << ',' << headers << '\n';
}
