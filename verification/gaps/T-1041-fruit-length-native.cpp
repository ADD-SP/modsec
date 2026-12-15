#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <string>

int main() {
    const std::string path = "/tmp/t1041-fruit-length.conf";
    std::ofstream rules(path);
    rules << "SecRuleEngine On\n"
          << "SecRequestBodyAccess On\n"
          << "SecRule REQUEST_METHOD \"@streq POST\" \"id:98301,phase:2,pass,log,msg:'apple-%{REQUEST_BODY_LENGTH}',logdata:'length=%{REQUEST_BODY_LENGTH}'\"\n"
          << "SecRule REQUEST_BODY \"@streq mango\" \"id:98302,phase:2,pass,log,msg:'plum-%{REQUEST_BODY_LENGTH}',logdata:'length=%{REQUEST_BODY_LENGTH}'\"\n";
    rules.close();

    modsecurity::ModSecurity engine;
    modsecurity::RulesSet set;
    std::cout << "load=" << set.loadFromUri(path.c_str()) << "\n";
    for (const auto &sample : {std::pair<const char *, int>{"mango", 5}, {"plum", 4}, {"", 0}}) {
        modsecurity::Transaction tx(&engine, &set, nullptr);
        tx.processURI("/fruit", "POST", "1.1");
        tx.addRequestHeader("Content-Type", "text/plain");
        tx.processRequestHeaders();
        if (sample.second != 0) {
            tx.appendRequestBody(reinterpret_cast<const unsigned char *>(sample.first), sample.second);
        }
        tx.processRequestBody();
        std::cout << "body=[" << sample.first << "]";
        for (const auto &message : tx.m_rulesMessages) {
            std::cout << " id=" << message.m_rule.m_ruleId << " msg=[" << message.m_message
                      << "] data=[" << message.m_data << "]";
        }
        std::cout << "\n";
    }
}
