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
    std::ifstream rulefile("verification/ordinary-key-spelling/producer/rules.txt");
    std::string text((std::istreambuf_iterator<char>(rulefile)), {});
    for (const auto &mode : {"log", "nolog"}) {
      for (const auto &uri : {"/garden?PoT=seedling", "/garden?pot=seedling", "/garden?PoT=leaf"}) {
        std::string rules=text; replace(rules,"MODE",mode);
        modsecurity::RulesSet rs;
        if(rs.load(rules.c_str())<0) { std::cerr << rs.m_parserError.str(); return 1; }
        modsecurity::Transaction tx(&engine,&rs,nullptr);
        std::cout << "CASE " << mode << " " << uri << '\n';
        std::cout << "uri-return=" << tx.processURI(uri,"GET","1.1") << '\n';
        tx.addRequestHeader("Host","garden.test");
        std::cout << "phase-return=" << tx.processRequestHeaders() << '\n';
        for(auto &m:tx.m_rulesMessages)
            std::cout << m.m_message << " data=" << m.m_data << " reference=" << m.m_reference << "\nmatch=" << m.m_match << '\n';
        modsecurity::ModSecurityIntervention it={0,0,nullptr,nullptr,0};
        std::cout << "intervention=" << tx.intervention(&it) << '\n';
    }
    }
}
