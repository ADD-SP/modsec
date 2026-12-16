#include <fstream>
#include <iostream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
int main(int argc, char** argv) {
    if (argc != 3 && argc != 4) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << "VERSION " << engine.whoAmI() << "\n";
    int loaded=rules.loadFromUri(argv[1]);
    std::cout << "LOAD " << loaded << " ERROR " << rules.getParserError() << "\n";
    if (loaded < 0) return 0;
    std::ifstream input(argv[2]);
    std::string uri; int index=0;
    while(std::getline(input,uri)) {
        if (argc == 4) {
            engine.m_global_collection->del("apple", "fruit", rules.m_secWebAppId.m_value);
            engine.m_global_collection->del("pear", "fruit", rules.m_secWebAppId.m_value);
            if (uri == "/empty") engine.m_global_collection->storeOrUpdateFirst("apple", "fruit", rules.m_secWebAppId.m_value, "");
            if (uri == "/filled") {
                engine.m_global_collection->storeOrUpdateFirst("apple", "fruit", rules.m_secWebAppId.m_value, "red");
                engine.m_global_collection->storeOrUpdateFirst("pear", "fruit", rules.m_secWebAppId.m_value, "plum");
            }
        }
        modsecurity::Transaction tx(&engine,&rules,nullptr);
        int u=tx.processURI(uri.c_str(),"GET","1.1");
        int h=tx.processRequestHeaders();
        std::cout << "TX " << ++index << " " << uri << " URI " << u << " HEADERS " << h << " MESSAGES " << tx.m_rulesMessages.size() << "\n";
        for (const auto& m:tx.m_rulesMessages)
            std::cout << "RULE " << m.m_rule.m_ruleId << " MSG [" << m.m_message << "] DATA [" << m.m_data << "]\n";
    }
}
