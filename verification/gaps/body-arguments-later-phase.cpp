// Benign local comparison of later-phase body arguments with unmodified v3.0.17.
#include <iostream>
#include <string>

#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"

int main(int argc, char **argv) {
    if (argc != 3) return 2;
    const int phase = std::stoi(argv[1]);
    const bool json = std::string(argv[2]) == "json";
    const std::string target = json ? "ARGS:json.fruit" : "ARGS_POST:fruit";
    const std::string body = json ? R"({"fruit":"pear"})" : "fruit=pear&fruit=plum";
    const std::string content_type = json ? "application/json" : "application/x-www-form-urlencoded";
    const std::string rules_text = std::string(
        "SecRuleEngine On\nSecRequestBodyAccess On\nSecResponseBodyAccess On\n"
        "SecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" "
        "\"id:219806,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n") +
        "SecRule " + target + " \"@streq pear\" \"id:219801,phase:" +
        std::to_string(phase) + ",deny,status:418\"\n";

    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const int loaded = rules.load(rules_text.c_str());
    std::cout << "loaded=" << loaded << " parser_error=" << rules.getParserError() << '\n';
    if (loaded < 0) return 2;

    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processURI("/submit?fruit=query&keep=query", "POST", "HTTP/1.1");
    tx.addRequestHeader("Content-Type", content_type);
    tx.processRequestHeaders();
    tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
    tx.processRequestBody();
    tx.processResponseHeaders(200, "HTTP/1.1");
    const std::string response = "response";
    tx.appendResponseBody(reinterpret_cast<const unsigned char *>(response.data()), response.size());
    tx.processResponseBody();
    if (phase == 5) tx.processLogging();
    modsecurity::ModSecurityIntervention intervention{};
    const bool denied = tx.intervention(&intervention);
    std::cout << "processor=" << (json ? "JSON" : "URLENCODED")
              << " phase=" << phase << " denied=" << denied
              << " status=" << intervention.status << '\n';
    return denied && intervention.status == 418 ? 0 : 1;
}
