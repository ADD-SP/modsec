#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <iostream>

int main() {
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const char *source =
        "SecRuleEngine On\n"
        "SecResponseBodyAccess On\n"
        "SecRule RESPONSE_CONTENT_LENGTH \"@streq 5\" "
        "\"id:1,phase:4,deny,status:451\"\n";
    if (rules.load(source) < 0) {
        std::cerr << rules.getParserError() << '\n';
        return 2;
    }

    modsecurity::Transaction transaction(&engine, &rules, nullptr);
    transaction.processResponseHeaders(200, "HTTP/1.1 200 OK");
    transaction.addResponseHeader("Content-Length", "999");
    const unsigned char body[] = "fruit";
    transaction.appendResponseBody(body, sizeof(body) - 1);
    transaction.processResponseBody();
    modsecurity::ModSecurityIntervention intervention{};
    std::cout << transaction.intervention(&intervention) << '\n';
    return 0;
}
