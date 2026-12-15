#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>

using namespace modsecurity;

static void run(const char *label, const char *rule, const char *value) {
    ModSecurity engine;
    RulesSet rules;
    const int loaded = rules.load(rule);
    std::cout << label << " load=" << loaded;
    if (loaded < 0) { std::cout << " error=" << rules.m_parserError.str() << '\n'; return; }
    Transaction tx(&engine, &rules, nullptr);
    int rc = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    if (rc >= 0) rc = tx.processURI("/fruit", "GET", "1.1");
    if (rc >= 0) rc = tx.processRequestHeaders();
    if (rc >= 0 && value) rc = tx.addResponseHeader("X-Fruit-Count", value);
    if (rc >= 0) rc = tx.processResponseHeaders(200, "HTTP/1.1");
    ModSecurityIntervention intervention{};
    const bool denied = tx.intervention(&intervention);
    std::cout << " request/response=" << rc << " intervention=" << denied
              << " status=" << (denied ? intervention.status : 0) << '\n';
}

int main() {
    std::cout << "native=" << ModSecurity().whoAmI() << '\n';
    const char *numeric = "SecRuleEngine On\nSecRule RESPONSE_HEADERS:X-Fruit-Count \"@gt 10\" \"id:69301,phase:3,deny,status:451\"\n";
    const char *zero = "SecRuleEngine On\nSecRule RESPONSE_HEADERS:X-Fruit-Count \"@eq 0\" \"id:69303,phase:3,deny,status:453\"\n";
    const char *length = "SecRuleEngine On\nSecAction \"id:918,phase:3,pass,nolog,setvar:TX.limit=3\"\nSecRule RESPONSE_HEADERS:X-Fruit-Count \"@gt %{TX.limit}\" \"id:919,phase:3,deny,status:419,t:length\"\n";
    run("count-12", numeric, "12"); run("count-9", numeric, "9");
    run("count-missing", numeric, nullptr); run("zero-present", zero, "0");
    run("zero-missing", zero, nullptr); run("length-pear", length, "pear");
    run("length-fig", length, "fig"); run("length-empty", length, "");
}
