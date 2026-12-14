// Offline header-only executor using the published ModSecurity v3.0.17 API.
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"
#include "modsecurity/intervention.h"
#include "modsecurity/reading_logs_via_rule_message.h"

static std::string unhex(const std::string &s) {
    std::string out;
    for (size_t i=0; i+1<s.size(); i+=2) {
        unsigned int n=0; std::istringstream in(s.substr(i,2)); in >> std::hex >> n;
        out.push_back(static_cast<char>(n));
    }
    return out;
}
static std::string hex(const std::string &s) {
    static const char d[]="0123456789abcdef"; std::string out;
    for (unsigned char c:s) { out+=d[c>>4]; out+=d[c&15]; } return out.empty()?"-":out;
}
static std::vector<std::string> fields(const std::string &s) {
    std::vector<std::string> v; std::istringstream in(s); std::string x;
    while (std::getline(in,x,'\t')) v.push_back(x); return v;
}
int main() {
    modsecurity::ModSecurity ms;
    ms.setServerLogCb([](void*, const void*) {}, modsecurity::RuleMessageLogProperty);
    std::string line;
    while (std::getline(std::cin,line)) {
        try {
            auto f=fields(line); if(f.size()<4) throw std::runtime_error("expected rules, uri, method and version");
            modsecurity::RulesSet rules;
            auto ruleText=unhex(f[0]);
            if(rules.load(ruleText.c_str(), "synthetic-rules")<0) throw std::runtime_error("rule load failed");
            modsecurity::Transaction tx(&ms,&rules,nullptr);
            tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
            auto uri=unhex(f[1]), method=unhex(f[2]), version=unhex(f[3]);
            tx.processURI(uri.c_str(),method.c_str(),version.c_str());
            for(size_t i=4;i<f.size();++i) { auto p=f[i].find(':'); if(p!=std::string::npos) tx.addRequestHeader(unhex(f[i].substr(0,p)),unhex(f[i].substr(p+1))); }
            tx.processRequestHeaders();
            modsecurity::ModSecurityIntervention it{}; bool has=tx.intervention(&it);
            std::cout << "ok\t" << (has?"1":"0") << "\t" << (has?it.status:0) << "\t" << (has&&it.url?hex(it.url):"-") << "\n";
            modsecurity::intervention::free(&it);
        } catch(const std::exception &e) { std::cout << "error\t" << hex(e.what()) << "\n"; }
    }
}
