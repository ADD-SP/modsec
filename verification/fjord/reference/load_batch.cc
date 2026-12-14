// Batch public-API rule and transaction probe. Each record is three
// big-endian length-prefixed UTF-8 strings: SecLang, method, URI.
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <memory>
#include <string>
#include <vector>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/rule_message.h"
#include "modsecurity/transaction.h"

static std::vector<std::string> logged;
static void server_log(void *, const void *message) {
    if (message) logged.emplace_back(std::to_string(static_cast<const modsecurity::RuleMessage *>(message)->m_rule.m_ruleId));
}
static bool field(std::string &s) {
    unsigned char h[8]; std::cin.read(reinterpret_cast<char *>(h), 8);
    if (std::cin.gcount() == 0) return false;
    if (std::cin.gcount() != 8) std::exit(2);
    std::uint64_t n=0; for (auto c:h) n=(n<<8)|c;
    if(n>16*1024*1024) std::exit(2);
    s.resize(static_cast<std::size_t>(n)); std::cin.read(s.data(), static_cast<std::streamsize>(n));
    if(static_cast<std::uint64_t>(std::cin.gcount())!=n) std::exit(2);
    return true;
}
int main() {
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(server_log, modsecurity::RuleMessageLogProperty);
    for (;;) {
        std::string source, method, uri;
        if (!field(source)) break;
        if (!field(method) || !field(uri)) return 2;
        modsecurity::RulesSet rules;
        int errors=rules.load(source.c_str());
        logged.clear();
        bool intervention=false; int status=0;
        if(errors>=0) {
            auto tx=std::make_unique<modsecurity::Transaction>(&engine,&rules,nullptr);
            tx->processConnection("127.0.0.1",12345,"127.0.0.1",80);
            tx->processURI(uri.c_str(),method.c_str(),"1.1");
            tx->processRequestHeaders(); tx->processRequestBody();
            modsecurity::ModSecurityIntervention i{};
            intervention=tx->intervention(&i); if(intervention) status=i.status;
            if(i.url) free(i.url);
            if(i.log) free(i.log);
            tx->processLogging();
        }
        std::cout << (errors>=0?"ACCEPT":"REJECT") << '\t';
        for(std::size_t i=0;i<logged.size();++i) std::cout<<(i?",":"")<<logged[i];
        std::cout << '\t' << (intervention?status:0) << '\n';
    }
}
