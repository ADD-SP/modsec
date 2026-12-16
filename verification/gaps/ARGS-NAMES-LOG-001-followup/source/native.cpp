#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/collection/collection.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

static void snapshot(modsecurity::Transaction &t, const std::string &id, const char *stage) {
    std::cout << "SNAP\t" << id << '\t' << stage << '\n';
    size_t index=0;
    for (const auto &m : t.m_rulesMessages) {
        std::cout << "MSG\t" << index++ << '\t' << m.m_rule.m_ruleId << '\t'
                  << m.getPhase() << '\t' << m.m_message << '\t' << m.m_data << '\n';
    }
    for (const char *key : {"guava", "copy"}) {
        auto value=t.m_collections.m_tx_collection->resolveFirst(key);
        std::cout << "TX\t" << key << '\t' << (value ? *value : "<absent>") << '\n';
    }
}
int main(int argc,char **argv) {
    if (argc!=3) {std::cerr << "usage: native CONFIG INPUT_TSV\n";return 2;}
    modsecurity::ModSecurity engine;
    std::cout << "RUNTIME\t" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    int loaded=rules.loadFromUri(argv[1]);
    std::cout << "LOAD\t" << loaded << '\n';
    if (loaded<0) {std::cerr << rules.getParserError();return 3;}
    std::ifstream input(argv[2]);
    if (!input) return 4;
    std::string line;
    while(std::getline(input,line)) {
        std::vector<std::string> f;
        size_t start=0,pos;
        while((pos=line.find('\t',start))!=std::string::npos) {f.push_back(line.substr(start,pos-start));start=pos+1;}
        f.push_back(line.substr(start));
        if(f.size()!=4) return 5;
        modsecurity::Transaction t(&engine,&rules,nullptr);
        std::cout << "INPUT\t" << line << '\n';
        std::cout << "RET\tconnection\t" << t.processConnection("127.0.0.1",12345,"127.0.0.1",8080) << '\n';
        // Installed header's second parameter is misnamed protocol; implementation is URI, method, version.
        std::cout << "RET\turi\t" << t.processURI(f[2].c_str(),f[1].c_str(),"1.1") << '\n';
        t.addRequestHeader("Host","fruit.invalid");
        if(f[1]=="POST") {
            t.addRequestHeader("Content-Type","application/x-www-form-urlencoded");
            t.addRequestHeader("Content-Length",std::to_string(f[3].size()));
        }
        std::cout << "RET\theaders\t" << t.processRequestHeaders() << '\n';
        snapshot(t,f[0],"headers");
        if(!f[3].empty())
            std::cout << "RET\tappend_body\t" << t.appendRequestBody(reinterpret_cast<const unsigned char *>(f[3].data()),f[3].size()) << '\n';
        std::cout << "RET\tbody\t" << t.processRequestBody() << '\n';
        snapshot(t,f[0],"body");
        std::cout << "RET\tlogging\t" << t.processLogging() << '\n';
        snapshot(t,f[0],"logging");
    }
}
