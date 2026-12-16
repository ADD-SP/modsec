#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <stdexcept>
std::string read(const std::string &p) { std::ifstream f(p); if (!f) throw std::runtime_error(p); return {std::istreambuf_iterator<char>(f), {}}; }
std::string hex(const std::string &s) { static const char h[]="0123456789abcdef"; std::string out; for (unsigned char c:s) {out+=h[c>>4];out+=h[c&15];} return out; }
int main(int argc, char **argv) {
    if (argc!=3) return 2;
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    if (rules.loadFromUri(argv[1]) < 0) { std::cerr<<rules.getParserError();return 3; }
    for (std::string schedule:{"single","ordinary_twice","optin_twice","optin_thrice"}) {
        for (std::string label:{"hit","miss","fresh"}) {
            auto body=read(std::string(argv[2])+"/"+(label=="miss"?"miss.body":"hit.body"));
            modsecurity::Transaction tx(&engine,&rules,nullptr);
            // Entirely synthetic local API setup; creates no network connection.
            tx.processConnection("127.0.0.1",1234,"127.0.0.1",80);
            tx.processURI("/fruit","GET","1.1");
            std::cout<<"CASE\t"<<schedule<<'\t'<<label<<'\n';
            std::cout<<"RET\tp1\t"<<tx.processRequestHeaders()<<'\n';
            std::cout<<"RET\tp2\t"<<tx.processRequestBody()<<'\n';
            tx.addResponseHeader("Content-Type","text/plain");
            std::cout<<"RET\tp3\t"<<tx.processResponseHeaders(200,"HTTP/1.1")<<'\n';
            tx.appendResponseBody(reinterpret_cast<const unsigned char*>(body.data()),body.size());
            int calls=schedule=="single"?1:schedule=="optin_thrice"?3:2;
            for (int i=1;i<=calls;++i) {
                std::cout<<"RET\tp4_"<<i<<'\t'<<tx.processResponseBody()<<'\n';
                std::cout<<"SNAP\tp4_"<<i<<'\t'<<tx.m_rulesMessages.size()<<'\n';
            }
            std::cout<<"RET\tp5\t"<<tx.processLogging()<<'\n';
            for (const auto &m:tx.m_rulesMessages) std::cout<<"MSG\t"<<m.m_rule.m_ruleId<<'\t'<<hex(m.m_message)<<'\t'<<hex(m.m_data)<<'\n';
            std::cout<<"BODY\t"<<hex(std::string(reinterpret_cast<const char*>(tx.getResponseBody()),tx.getResponseBodyLength()))<<'\n';
        }
    }
}
