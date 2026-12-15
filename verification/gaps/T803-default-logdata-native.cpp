#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <string>

static void run(const char *name, const std::string &rules) {
    const std::string path = std::string("/tmp/logdata-") + name + ".conf";
    std::ofstream file(path);
    file << "SecRuleEngine On\n" << rules;
    file.close();

    modsecurity::ModSecurity engine;
    modsecurity::RulesSet set;
    std::cout << name << " load=" << set.loadFromUri(path.c_str()) << "\n";
    modsecurity::Transaction tx(&engine, &set, nullptr);
    tx.processURI("/", "GET", "1.1");
    tx.processRequestHeaders();
    for (const auto &message : tx.m_rulesMessages) {
        std::cout << "  rule " << message.m_rule.m_ruleId << " data=["
                  << message.m_data << "]\n";
    }
}

int main() {
    const std::string absent =
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:10,phase:1,pass,log,msg:'no default apple'\"\n";
    const std::string early =
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:11,phase:1,pass,log,msg:'early apple'\"\n";
    const std::string defaults =
        "SecDefaultAction \"phase:1,pass,logdata:'default-pear'\"\n";
    const std::string later =
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:12,phase:1,pass,log,msg:'own-apple'\"\n"
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:13,phase:1,pass,log,msg:'own-apple',logdata:'own-plum'\"\n"
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:14,phase:1,pass,log,msg:'own-apple'\"\n";
    run("absent", absent);
    run("default-before", defaults + early + later);
    run("rule-before", early + defaults + later);
}
