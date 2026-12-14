#include <cstdlib>
#include <modsecurity/intervention.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <iostream>

using namespace modsecurity;

void run(const char *label, const char *rule, bool missing) {
    ModSecurity engine;
    RulesSet rules;
    const int loaded = rules.load(rule);
    std::cout << label << " load=" << loaded << " error=" << rules.getParserError() << '\n';
    if (loaded < 0) return;
    Transaction tx(&engine, &rules, nullptr);
    const int connection = tx.processConnection(missing ? "" : "192.0.2.256", 12345,
        "198.51.100.9", 80);
    const int uri = tx.processURI("/probe", "GET", "1.1");
    const int headers = tx.processRequestHeaders();
    ModSecurityIntervention intervention{};
    const bool has_intervention = tx.intervention(&intervention);
    std::cout << "conn=" << connection << " uri=" << uri << " headers=" << headers
        << " intervention=" << has_intervention << " status=" << intervention.status
        << " disruptive=" << intervention.disruptive << '\n';
    intervention::free(&intervention);
}

int main() {
    run("missing",
        "SecRuleEngine On\nSecAction \"id:912020,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog\"\n",
        true);
    run("malformed",
        "SecRuleEngine On\nSecAction \"id:912023,phase:1,initcol:ip=192.0.2.256,pass,nolog\"\n",
        false);
    run("bad syntax",
        "SecRuleEngine On\nSecAction \"id:912013,phase:1,initcol:ip,pass,nolog\"\n",
        false);
}
