#include <fstream>
#include <sstream>
#include <iostream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
static void replace(std::string &s, const std::string &from, const std::string &to) {
    s.replace(s.find(from), from.size(), to);
}
int main() {
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    std::ifstream input("verification/ordinary-key-spelling/cases.tsv");
    std::ifstream rulefile("verification/ordinary-key-spelling/rules.txt");
    std::string text((std::istreambuf_iterator<char>(rulefile)), {});
    std::string line;
    while(std::getline(input,line)) {
        std::istringstream fields(line); std::string target, transform, uri;
        fields >> target >> transform >> uri;
        std::string rules=text; replace(rules,"TARGET",target); replace(rules,"TRANSFORM",transform);
        modsecurity::RulesSet rs;
        if(rs.load(rules.c_str())<0) { std::cerr << rs.m_parserError.str(); return 1; }
        modsecurity::Transaction tx(&engine,&rs,nullptr);
        std::cout << "CASE " << line << '\n';
        std::cout << "uri-return=" << tx.processURI(uri.c_str(),"GET","1.1") << '\n';
        tx.addRequestHeader("Host","garden.test");
        std::cout << "phase-return=" << tx.processRequestHeaders() << '\n';
        for(auto &m:tx.m_rulesMessages)
            std::cout << m.m_message << " data=" << m.m_data << " reference=" << m.m_reference << "\nmatch=" << m.m_match << '\n';
        modsecurity::ModSecurityIntervention it={0,0,nullptr,nullptr,0};
        std::cout << "intervention=" << tx.intervention(&it) << '\n';
    }
}
