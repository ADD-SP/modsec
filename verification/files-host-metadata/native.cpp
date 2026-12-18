#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <fstream>
#include <sstream>
static void log(void *, const void *p) {
    const auto *m = static_cast<const modsecurity::RuleMessage *>(p);
    std::cout << "log " << m->m_rule.m_ruleId << " " << m->m_data << "\n";
}
int main(int argc, char **argv) {
    if (argc != 4) return 2;
    std::ifstream f(argv[1]), b(argv[2], std::ios::binary);
    std::stringstream rules, body; rules << f.rdbuf(); body << b.rdbuf();
    modsecurity::ModSecurity e; e.setServerLogCb(log, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet r; int loaded = r.load(rules.str().c_str());
    std::cout << "version " << e.whoAmI() << " load " << loaded << "\n";
    if (loaded < 0) { std::cerr << r.getParserError(); return 1; }
    for (int i=0;i<2;++i) {
        modsecurity::Transaction t(&e, &r, nullptr);
        std::cout << "transaction " << i << "\n";
        t.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
        t.processURI("/fruit", i == 0 ? "POST" : "GET", "1.1");
        if (i == 0) t.addRequestHeader("Content-Type", argv[3]);
        int rc = t.processRequestHeaders(); std::cout << "headers " << rc << "\n";
        if (i == 0) t.appendRequestBody(reinterpret_cast<const unsigned char *>(body.str().data()), body.str().size());
        rc = t.processRequestBody(); std::cout << "body " << rc << "\n";
        t.addResponseHeader("Content-Type", "text/plain");
        rc = t.processResponseHeaders(200, "HTTP/1.1"); std::cout << "response " << rc << "\n";
    }
}
