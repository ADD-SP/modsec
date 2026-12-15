#include <iostream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

using namespace modsecurity;

int main() {
    ModSecurity ms;
    struct Case { const char *selector; const char *value; };
    const Case cases[] = {
        {"ARGS:json.array_0.label", "apple"},
        {"ARGS:json.array_1.array_0", "pear"},
        {"ARGS:json.array_2", "plum"},
        {"ARGS:json.array_3.label", "lime"},
    };
    const std::string body = R"([{"label":"apple"},["pear"],"plum",{"label":"lime"}])";
    for (size_t i = 0; i < sizeof(cases) / sizeof(cases[0]); ++i) {
        const std::string rule = std::string(
            "SecRuleEngine On\nSecRequestBodyAccess On\n"
            "SecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" "
            "\"id:99,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n") +
            "SecRule " + cases[i].selector + " \"@streq " + cases[i].value +
            "\" \"id:1,phase:2,deny,status:403\"\n";
        RulesSet rules;
        const int loaded = rules.load(rule.c_str());
        Transaction tx(&ms, &rules, nullptr);
        std::string uri = "/", method = "POST", proto = "HTTP/1.1", ct = "application/json";
        tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        tx.processURI(uri.c_str(), proto.c_str(), method.c_str());
        tx.addRequestHeader("Content-Type", ct);
        tx.processRequestHeaders();
        tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
        const int body_result = tx.processRequestBody();
        ModSecurityIntervention intervention{};
        const int hit = tx.intervention(&intervention);
        std::cout << cases[i].selector << " expected=" << cases[i].value
                  << " load=" << loaded << " body=" << body_result
                  << " hit=" << hit << " status=" << intervention.status << '\n';
    }
}
