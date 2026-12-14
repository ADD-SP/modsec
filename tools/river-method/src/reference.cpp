// Verification-only caller of the unmodified ModSecurity C++ public API.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <vector>

static int nibble(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    return -1;
}
static bool unhex(const std::string& s, std::string& out) {
    if (s.size() % 2) return false;
    out.clear();
    for (size_t i=0; i<s.size(); i+=2) {
        int a=nibble(s[i]), b=nibble(s[i+1]);
        if (a<0 || b<0) return false;
        out.push_back(static_cast<char>(a*16+b));
    }
    return true;
}
static std::string hex(const std::string& s) {
    static const char* d="0123456789abcdef";
    std::string o;
    for (unsigned char c:s) { o.push_back(d[c>>4]); o.push_back(d[c&15]); }
    return o;
}
int main() {
    std::string line;
    auto* ms = new modsecurity::ModSecurity();
    ms->setConnectorInformation("River local synthetic verifier");
    while (std::getline(std::cin,line)) {
        auto tab=line.find('\t');
        if (tab==std::string::npos || line.find('\t',tab+1)!=std::string::npos) return 2;
        std::string rules, meths;
        if (!unhex(line.substr(0,tab),rules) || rules.empty()) return 2;
        std::vector<std::string> methods;
        std::string list=line.substr(tab+1);
        if (!list.empty()) {
            std::stringstream ss(list); std::string item;
            while (std::getline(ss,item,',')) {
                std::string m; if (!unhex(item,m) || m.empty()) return 2;
                methods.push_back(m);
            }
        }
        modsecurity::RulesSet rs;
        int loaded=rs.load(rules.c_str());
        std::ostringstream out;
        out << "load=" << loaded << ";accepted=" << (loaded > 0)
            << ";reason=" << hex(rs.getParserError())
            << ";scope=load,method,intervention,status;raw_load=" << loaded;
        // RulesSet::load returns a positive rule count on success, zero on error.
        if (loaded>0) for (size_t i=0;i<methods.size();++i) {
            modsecurity::Transaction tx(ms,&rs,nullptr);
            int c=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
            int u=tx.processURI("/example",methods[i].c_str(),"HTTP/1.1");
            int h=tx.processRequestHeaders();
            modsecurity::ModSecurityIntervention it{};
            bool intervened=tx.intervention(&it);
            out << ";tx=" << i << ";connection=" << c << ";uri=" << u
                << ";headers=" << h << ";intervention=" << intervened
                << ";id=unavailable;status=" << (intervened ? std::to_string(it.status) : "unavailable")
                << ";disruptive=" << (intervened ? std::to_string(it.disruptive) : "unavailable");
            modsecurity::intervention::free(&it);
        }
        std::cout << out.str() << '\n';
    }
    delete ms;
    return 0;
}
