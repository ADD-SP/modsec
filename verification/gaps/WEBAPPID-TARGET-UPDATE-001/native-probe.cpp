#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
using namespace modsecurity;
static void run(const char *label, bool update) {
    const int id = update ? 1101 : 1102;
    std::string source = "SecRuleEngine On\nSecWebAppId " + std::string(label) +
        "\nSecRule REQUEST_METHOD \"@streq fruit\" \"id:" + std::to_string(id) +
        ",phase:1,pass,msg:'label-match',logdata:'label=%{WEBAPPID}'\"\n";
    if (update) source += "SecRuleUpdateTargetById " + std::to_string(id) + " \"WEBAPPID\"\n";
    RulesSet rules;
    std::cout << "label=" << label << " update=" << update << " load=" << rules.load(source.c_str());
    if (rules.m_parserError.str().size()) std::cout << " error=" << rules.m_parserError.str();
    Transaction tx(new ModSecurity(), &rules, nullptr);
    tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    tx.processURI("/", "GET", "1.1");
    tx.processRequestHeaders();
    std::cout << " messages=" << tx.m_rulesMessages.size();
    for (const auto &message : tx.m_rulesMessages) std::cout << " " << RuleMessage::log(message);
    std::cout << '\n';
}
int main() { std::cout << ModSecurity().whoAmI() << '\n'; run("fruit", true); run("fruit", false); run("pear", true); }
