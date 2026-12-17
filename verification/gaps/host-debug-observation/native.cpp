// Ordinary offline public-API probe; no library/source modifications.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/debug_log.h>
#include <iostream>
int main() {
    modsecurity::ModSecurity engine;
    std::cout << "version=" << engine.whoAmI() << "\n";
    const char *source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:732001,phase:1,pass,log,msg:'apple'\"\n";
    for (int level : {0, 4, 5}) {
        modsecurity::RulesSet rules;
        std::cout << "load=" << rules.load(source) << "\n";
        std::string error;
        rules.m_debugLog->setDebugLogFile("/tmp/T2490-native-debug.log", &error);
        if (!error.empty()) { std::cerr << error; return 1; }
        rules.m_debugLog->setDebugLogLevel(level);
        std::cout << "host_level=" << rules.m_debugLog->getDebugLogLevel() << "\n";
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "uri=" << tx.processURI("/fruit/apple", "POST", "1.1") << "\n";
        std::cout << "headers=" << tx.processRequestHeaders() << "\n";
        std::cout << "logging=" << tx.processLogging() << "\n";
    }
}
