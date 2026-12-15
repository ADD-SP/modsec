#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <string>

using namespace modsecurity;

static void run(const std::string &label, const std::string &target,
                const std::string &base, bool response, bool matching) {
    const int id = 64300 + static_cast<int>(label.size()) + (matching ? 100 : 0);
    const int status = 490 + (matching ? 1 : 0);
    const std::string condition = target == "REQUEST_PROTOCOL" ? (matching ? "HTTP/1.1" : "HTTP/2.0") :
        target == "REQUEST_LINE" ? (matching ? "GET /fruit HTTP/1.1" : "GET /other HTTP/1.1") :
        target == "RESPONSE_CONTENT_TYPE" ? (matching ? "text/plain" : "application/json") :
        (matching ? "apple" : "pear");
    const std::string msg = "t643-" + label + (matching ? "-hit" : "-miss");
    std::string rules_text = "SecRuleEngine On\n";
    if (base == "direct") {
        rules_text += "SecRule " + target + " \"@streq " + condition + "\" \"id:" +
            std::to_string(id) + ",phase:" + (response ? "3" : "1") +
            ",deny,status:" + std::to_string(status) + ",msg:'" + msg + "'\"\n";
    } else {
        rules_text += "SecRule REQUEST_METHOD \"@streq " + condition + "\" \"id:" +
            std::to_string(id) + ",phase:" + (response ? "3" : "1") +
            ",deny,status:" + std::to_string(status) + ",msg:'" + msg + "'\"\n";
        rules_text += "SecRuleUpdateTargetById " + std::to_string(id) + " \"" + target + "\"\n";
    }
    ModSecurity engine;
    RulesSet rules;
    const int loaded = rules.load(rules_text.c_str());
    std::cout << label << '-' << base << (matching ? "-hit" : "-miss") << " load=" << loaded;
    if (loaded < 0) { std::cout << " error=" << rules.m_parserError.str() << '\n'; return; }
    Transaction tx(&engine, &rules, nullptr);
    int rc = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    if (rc >= 0) rc = tx.processURI("/fruit", "GET", "1.1");
    if (rc >= 0) rc = tx.addRequestHeader("X-Fruit", "apple");
    if (rc >= 0) rc = tx.processRequestHeaders();
    std::cout << " request=" << rc;
    if (response) {
        if (rc >= 0 && target == "RESPONSE_CONTENT_TYPE") rc = tx.addResponseHeader("Content-Type", "text/plain");
        if (rc >= 0) rc = tx.addResponseHeader("X-Fruit", "apple");
        if (rc >= 0) rc = tx.processResponseHeaders(200, "HTTP/1.1");
        std::cout << " response=" << rc;
    }
    ModSecurityIntervention intervention{};
    const bool disrupted = tx.intervention(&intervention);
    std::cout << " intervention=" << disrupted << " status=" << (disrupted ? intervention.status : 0);
    for (const auto &message : tx.m_rulesMessages) {
        std::cout << " rule=" << message.m_rule.m_ruleId << " msg=" << RuleMessage::log(message);
    }
    std::cout << '\n';
}

int main() {
    std::cout << "native=" << ModSecurity().whoAmI() << '\n';
    for (const auto &target : {std::string("REQUEST_PROTOCOL"), std::string("REQUEST_LINE"),
                               std::string("RESPONSE_CONTENT_TYPE"), std::string("RESPONSE_HEADERS:X-Fruit")}) {
        const bool response = target.rfind("RESPONSE_", 0) == 0;
        for (const auto &base : {std::string("direct"), std::string("update")})
            for (bool matching : {true, false}) run(target, target, base, response, matching);
    }
}
