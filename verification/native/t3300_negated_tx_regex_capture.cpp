#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <iostream>

static void log_message(void *, const void *value) {
    const auto *message =
        static_cast<const modsecurity::RuleMessage *>(value);
    std::cout << modsecurity::RuleMessage::log(*message) << '\n';
}

int main() {
    using namespace modsecurity;
    ModSecurity modsecurity;
    modsecurity.setServerLogCb(log_message, RuleMessageLogProperty);
    RulesSet rules;
    const char *source =
        "SecRuleEngine On\n"
        "SecAction \"id:9300,phase:1,pass,nolog,setvar:TX.fruit_apple=apple,setvar:TX.fruit_pear=pear\"\n"
        "SecRule TX:/^fruit_/ \"!@rx ^(kiwi)$\" \"id:9301,phase:1,pass,log,capture,msg:'negated selector',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}|%{TX.0}|%{TX.1}',setvar:TX.selected=%{MATCHED_VAR_NAME}\"\n"
        "SecRule TX:selected \"@streq TX:fruit_pear\" \"id:9303,phase:2,pass,log,msg:'selected witness'\"\n";
    if (rules.load(source) < 0) {
        std::cerr << rules.getParserError() << '\n';
        return 2;
    }
    Transaction transaction(&modsecurity, &rules, nullptr);
    transaction.processURI("/", "GET", "HTTP/1.1");
    transaction.addRequestHeader("Host", "localhost");
    transaction.processRequestHeaders();
    transaction.processRequestBody();
    transaction.processLogging();
}
