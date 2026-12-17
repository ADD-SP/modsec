#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <fstream>
#include <sstream>
#include <string>
void delivered(void *, const void *p) {
    const auto &m = *static_cast<const modsecurity::RuleMessage *>(p);
    std::cout << "D|" << m.m_message << "|" << m.m_data << "\n";
}
int main(int argc, char **argv) {
    if (argc == 2 && std::string(argv[1]) == "--version") {
        modsecurity::ModSecurity version_engine;
        std::cout << version_engine.whoAmI() << "\n";
        return 0;
    }
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(delivered, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    if (rules.loadFromUri(argv[1]) < 0) { std::cerr << rules.getParserError(); return 3; }
    std::cout << "LOAD\n";
    std::ifstream inputs(argv[2]);
    std::string row;
    int index=0;
    while (std::getline(inputs,row)) {
        std::cout << "T|" << index++ << "\n";
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        
        std::istringstream fields(row);
        std::string field, uri, body;
        std::getline(fields,uri,'\t');
        std::getline(fields,body,'\t');
        tx.processURI(uri.c_str(),"POST","1.1");
        tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded");
        while (std::getline(fields,field,'\t')) {
            auto colon=field.find(':');
            if (colon==std::string::npos) continue;
            tx.addRequestHeader(field.substr(0,colon),field.substr(colon+1));
            tx.addResponseHeader(field.substr(0,colon),field.substr(colon+1));
        }
        if (tx.processRequestHeaders()!=1) return 4;
        tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()),body.size());
        int returns[] = {tx.processRequestBody(),
            tx.processResponseHeaders(200,"HTTP/1.1"),tx.processResponseBody(),tx.processLogging()};
        for (int r: returns) if (r!=1) return 4;
        for (const auto &m:tx.m_rulesMessages)
            std::cout << "R|" << m.m_message << "|" << m.m_data << "\n";
    }
}
