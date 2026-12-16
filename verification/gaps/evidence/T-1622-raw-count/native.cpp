#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <string>
int main(int argc, char** argv) {
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << "VERSION\t" << engine.whoAmI() << "\n";
    int loaded=rules.loadFromUri(argv[1]);
    std::cout << "LOAD\t" << loaded << "\n";
    if (loaded < 0) { std::cout << "ERROR\t" << rules.getParserError() << "\n"; return 1; }
    std::ifstream input(argv[2]);
    if (!input) return 2;
    std::string line;
    while (std::getline(input,line)) {
        auto tab=line.find('\t');
        if (tab==std::string::npos) return 2;
        std::string label=line.substr(0,tab), uri=line.substr(tab+1);
        modsecurity::Transaction tx(&engine,&rules,nullptr);
        std::cout << "REQUEST\t" << label << "\t" << uri << "\n";
        int c=tx.processConnection("127.0.0.1",10000,"127.0.0.1",80);
        int u=tx.processURI(uri.c_str(),"GET","1.1");
        tx.addRequestHeader("Host","fruit");
        int h=tx.processRequestHeaders();
        std::cout << "RETURNS\t" << c << "\t" << u << "\t" << h << "\n";
        for (const auto& rm:tx.m_rulesMessages)
            std::cout << "MESSAGE\t" << rm.m_rule.m_ruleId << "\t" << rm.m_message << "\t" << rm.m_data << "\n";
    }
}
