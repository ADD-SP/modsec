#include <iostream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

using namespace modsecurity;

int main() {
    ModSecurity ms;
    struct Case { const char *label; const char *body; const char *selector; bool expected; };
    // Same JSON activation and literal-value predicate in all four cases.
    const Case cases[] = {
        {"top-level bare key", R"({"fruit":"ripe"})", "ARGS:fruit", false},
        {"top-level prefixed key", R"({"fruit":"ripe"})", "ARGS:json.fruit", true},
        {"nested bare leaf", R"({"grove":{"fruit":"ripe"}})", "ARGS:fruit", false},
        {"nested prefixed leaf", R"({"grove":{"fruit":"ripe"}})", "ARGS:json.fruit", false},
        {"nested complete path", R"({"grove":{"fruit":"ripe"}})", "ARGS:json.grove.fruit", true},
    };
    for (const auto &test : cases) {
        const std::string rule = std::string(
            "SecRuleEngine On\nSecRequestBodyAccess On\n"
            "SecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" "
            "\"id:99,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n") +
            "SecRule " + test.selector +
            " \"@streq ripe\" \"id:1,phase:2,deny,status:403\"\n";
        RulesSet rules;
        const int loaded = rules.load(rule.c_str());
        Transaction tx(&ms, &rules, nullptr);
        std::string uri = "/", method = "POST", proto = "HTTP/1.1", ct = "application/json";
        tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        tx.processURI(uri.c_str(), proto.c_str(), method.c_str());
        tx.addRequestHeader("Content-Type", ct);
        tx.processRequestHeaders();
        const std::string body = test.body;
        tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
        const int body_result = tx.processRequestBody();
        ModSecurityIntervention intervention{};
        const int hit = tx.intervention(&intervention);
        std::cout << test.label << " selector=" << test.selector << " expected="
                  << test.expected << " load=" << loaded << " body=" << body_result
                  << " hit=" << hit << " status=" << intervention.status << '\n';
    }
}
