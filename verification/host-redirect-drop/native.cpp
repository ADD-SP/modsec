// Public API only: destinations are printed as inert bytes, never fetched.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <cstdlib>
#include <iostream>
#include <string>
static std::string hex(const char *p) {
    std::string out;
    if (p) for (unsigned char c : std::string(p)) {
        out += "0123456789abcdef"[c >> 4];
        out += "0123456789abcdef"[c & 15];
    }
    return out;
}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    std::cout << "version\t" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load\t" << (loaded >= 0) << '\n';
    if (loaded < 0) { std::cout << rules.getParserError(); return 0; }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1", 12000, "127.0.0.1", 80);
    tx.processURI("/fruit?param1=   test   &param2=test2", "GET", "1.1");
    tx.processRequestHeaders();
    tx.processRequestBody();
    modsecurity::ModSecurityIntervention it{};
    it.status = 200;
    bool intervention = tx.intervention(&it);
    std::cout << "intervention\t" << intervention << '\t' << it.status << '\t'
              << it.disruptive << '\t' << hex(it.url) << '\n';
    free(it.url);
    free(it.log);
}
