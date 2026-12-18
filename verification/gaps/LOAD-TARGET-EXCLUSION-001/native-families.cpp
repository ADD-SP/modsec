#include <iostream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri(argv[1]);
    std::cout << "version=" << engine.whoAmI() << " load=" << loaded
              << " error=" << rules.getParserError() << std::endl;
    if (loaded < 0) return 0;
    for (int fresh = 0; fresh < 2; ++fresh) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/fruit?apple=red&pear=green", "POST", "HTTP/1.1");
        tx.addRequestHeader("X-Apple", "red");
        tx.addRequestHeader("apple", "apple");
        tx.addRequestHeader("X-Pear", "green");
        tx.addRequestHeader("Cookie", "apple=red; pear=green");
        tx.addRequestHeader("Content-Type", "application/x-www-form-urlencoded");
        const int headers = tx.processRequestHeaders();
        const std::string body = "apple=red&pear=green";
        tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
        const int body_result = tx.processRequestBody();
        tx.addResponseHeader("X-Apple", "red");
        tx.addResponseHeader("X-Pear", "green");
        const int response = tx.processResponseHeaders(200, "HTTP/1.1");
        const int response_body = tx.processResponseBody();
        std::cout << "response_body=" << response_body << " ";
        std::cout << "fresh=" << fresh << " headers=" << headers << " body=" << body_result
                  << " response=" << response << " messages=" << tx.m_rulesMessages.size();
        for (const auto &message : tx.m_rulesMessages) std::cout << " id=" << message.m_rule.m_ruleId;
        std::cout << std::endl;
    }
}
