#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <string>
std::string decode(const std::string &s) {
    std::string out;
    for (size_t i=0;i<s.size();i+=2) out.push_back(static_cast<char>(std::stoul(s.substr(i,2),nullptr,16)));
    return out;
}
int main(int argc, char **argv) {
    if(argc!=3) return 2;
    modsecurity::ModSecurity engine;
    std::cerr << "IDENTITY\t" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    int loaded=rules.loadFromUri(argv[1]);
    std::cout << "LOAD\t" << loaded << "\t" << rules.m_parserError.str() << '\n';
    if(loaded<0) return 3;
    std::ifstream inputs(argv[2]); std::string line;
    while(std::getline(inputs,line)) {
        auto tab=line.find('\t'); if(tab==std::string::npos) return 4;
        std::string name=line.substr(0,tab), values=line.substr(tab+1);
        modsecurity::Transaction tx(&engine,&rules,nullptr);
        std::cout << "CASE\t" << name << '\n';
        std::cout << "CONNECTION\t" << tx.processConnection("127.0.0.1",12345,"127.0.0.1",80) << '\n';
        // The public signature calls argument two protocol; the API expects method here.
        std::cout << "URI\t" << tx.processURI("/textile-check","GET","1.1") << '\n';
        tx.addRequestHeader("Host","synthetic.local");
        if(values!="-") {
            size_t start=0;
            do {
                auto end=values.find(',',start);
                auto v=decode(values.substr(start,end==std::string::npos?end:end-start));
                tx.addRequestHeader(std::string("X-Textile"),v);
                if(end==std::string::npos) break;
                start=end+1;
            } while(true);
        }
        size_t seen=0;
        for(int phase=1;phase<=2;++phase) {
            int rc=phase==1?tx.processRequestHeaders():tx.processRequestBody();
            std::cout << "PHASE\t" << phase << '\t' << rc << '\n';
            modsecurity::ModSecurityIntervention intervention{};
            bool active=tx.intervention(&intervention);
            std::cout << "INTERVENTION\t" << phase << '\t' << active << '\t' << intervention.status << '\t' << intervention.disruptive << '\n';
            modsecurity::intervention::free(&intervention);
            size_t i=0;
            for(const auto &m:tx.m_rulesMessages) {
                if(i++<seen) continue;
                std::cout << "MSG\t" << phase << '\t' << m.m_rule.m_ruleId << '\t' << m.m_message << '\n';
                std::cerr << "RAW_MESSAGE\t" << name << '\t' << phase << '\t' << m.errorLog() << '\n';
            }
            seen=tx.m_rulesMessages.size();
        }
    }
}
