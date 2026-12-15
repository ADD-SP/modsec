#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
using namespace modsecurity;
static void cb(void*, const void* p) { std::cout << "LOG " << static_cast<const char*>(p) << '\n'; }
int main(int argc, char** argv) {
    if (argc != 2) return 2;
    ModSecurity ms;
    ms.setServerLogCb(cb, TextLogProperty);
    std::cout << "VERSION " << ms.whoAmI() << '\n';
    RulesSet rs;
    int loaded = rs.loadFromUri(argv[1]);
    std::cout << "LOAD " << loaded << '\n';
    if (loaded < 0) { std::cerr << rs.m_parserError.str(); return 1; }
    const char* uris[] = {"/fruit?fruit=apple", "/fruit", "/fruit?fruit=apple&fruit=pear", "/fruit?fruit=apple&color=red", "/fruit"};
    for (unsigned i = 0; i < 5; ++i) {
        std::string id = "fruit-" + std::to_string(i);
        Transaction tx(&ms, &rs, id.c_str(), nullptr);
        std::cout << "BEGIN " << id << " GET " << uris[i] << " headers=0 request_body=0 response_headers=0 response_body=0\n";
        int r = tx.processURI(uris[i], "GET", "HTTP/1.1"); std::cout << "URI " << r << '\n';
        r = tx.processRequestHeaders(); std::cout << "P1 " << r << '\n';
        r = tx.processRequestBody(); std::cout << "P2 " << r << '\n';
        r = tx.processResponseHeaders(200, "HTTP/1.1"); std::cout << "P3 " << r << '\n';
        r = tx.processResponseBody(); std::cout << "P4 " << r << '\n';
        r = tx.processLogging(); std::cout << "P5 " << r << '\n';
        ModSecurityIntervention it{};
        bool has = tx.intervention(&it);
        std::cout << "INTERVENTION " << has << " status=" << it.status << " disruptive=" << it.disruptive << '\n';
        if (it.url) free(it.url);
        if (it.log) free(it.log);
        std::cout << "END " << id << '\n';
    }
}
