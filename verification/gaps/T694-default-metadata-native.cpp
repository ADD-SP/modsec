#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <string>

int main() {
    modsecurity::ModSecurity engine;
    const std::string config =
        "SecRuleEngine On\n"
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:776,phase:1,pass,log,msg:'early kiwi',tag:'fruit:kiwi'\"\n"
        "SecDefaultAction \"phase:1,pass,tag:'fruit:apple',tag:'fruit:apple'\"\n"
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:777,phase:1,msg:'first plum'\"\n"
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:778,phase:1,msg:'own pear',tag:'fruit:pear'\"\n"
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:779,phase:1,msg:'miss cherry'\"\n";
    std::ofstream file("/tmp/t694-default-tag.conf");
    file << config;
    file.close();
    modsecurity::RulesSet rules;
    std::cout << "load=" << rules.loadFromUri("/tmp/t694-default-tag.conf") << "\n";
    for (const auto method : {"GET", "PUT", "GET"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/", method, "1.1");
        tx.processRequestHeaders();
        std::cout << "method=" << method << " records=" << tx.m_rulesMessages.size() << "\n";
        for (const auto &message : tx.m_rulesMessages) {
            std::cout << message.m_rule.m_ruleId << " msg=" << message.m_message << " tags=";
            for (const auto &tag : message.m_tags) std::cout << "[" << tag << "]";
            std::cout << "\n";
        }
    }
}
