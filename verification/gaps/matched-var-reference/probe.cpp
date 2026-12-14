#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>

#include <iostream>
#include <string>

using namespace modsecurity;

namespace {
int run_case(const char *label, const std::string &rules_text,
             const char *fruit) {
    ModSecurity modsec;
    RulesSet rules;
    const int loaded = rules.load(rules_text.c_str(), "matched-var-reference");
    std::cout << label << " load=" << loaded << " parser_errors="
              << rules.m_parserError.str() << '\n';
    if (loaded < 0) {
        return 1;
    }

    Transaction tx(&modsec, &rules, nullptr);
    tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
    tx.processURI("/", "GET", "1.1");
    tx.addRequestHeader("Host", "localhost");
    tx.addRequestHeader("X-Fruit", fruit);
    const int headers = tx.processRequestHeaders();
    ModSecurityIntervention intervention{};
    const bool blocked = tx.intervention(&intervention);
    std::cout << label << " fruit=" << fruit << " headers=" << headers
              << " intervention=" << blocked << " status="
              << intervention.status << '\n';
    return 0;
}
}  // namespace

int main() {
    const std::string direct =
        "SecRuleEngine On\n"
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" "
        "\"id:101,phase:1,deny,status:451\"\n";
    const std::string subsequent =
        "SecRuleEngine On\n"
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" "
        "\"id:201,phase:1,pass,nolog\"\n"
        "SecRule MATCHED_VAR \"@streq pear\" "
        "\"id:202,phase:1,deny,status:451\"\n";

    int result = 0;
    result |= run_case("direct", direct, "pear");
    result |= run_case("direct", direct, "apple");
    result |= run_case("subsequent", subsequent, "pear");
    result |= run_case("subsequent", subsequent, "apple");
    return result;
}
