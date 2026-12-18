// Offline component and public transaction probe; hex-framed inert inputs only.
#include <iostream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include "src/actions/transformations/base64_decode.h"
std::string hex(const std::string &s) {
    const char *digits = "0123456789abcdef"; std::string out;
    for (unsigned char c : s) { out += digits[c >> 4]; out += digits[c & 15]; }
    return out;
}
int main() {
    modsecurity::ModSecurity ms;
    std::cerr << ms.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    const char *source =
        "SecRuleEngine On\n"
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq 4150504c45\" \"id:27901,phase:1,deny,status:409,t:none,t:base64Decode,t:uppercase,t:hexEncode,chain\"\n"
        "SecRule REQUEST_METHOD \"@streq GET\" \"t:none\"\n";
    if (rules.load(source) < 0) { std::cerr << rules.m_parserError.str(); return 1; }
    modsecurity::actions::transformations::Base64Decode decoder("base64Decode");
    std::string id, encoded;
    while (std::cin >> id >> encoded) {
        std::string input;
        if (encoded != "-") {
            if (encoded.size() % 2) return 2;
            for (size_t i = 0; i < encoded.size(); i += 2)
                input += static_cast<char>(std::stoul(encoded.substr(i,2), nullptr,16));
        }
        auto output = input;
        bool converted = decoder.transform(output, nullptr);
        std::cout << id << '\t' << input.size() << '\t' << hex(input)
            << '\t' << output.size() << '\t' << hex(output) << '\t' << converted;
        for (const char *method : {"GET", "POST"}) {
            modsecurity::Transaction tx(&ms, &rules, nullptr);
            auto uri = tx.processURI("/fruit", method, "1.1");
            auto header = tx.addRequestHeader("X-Fruit", input);
            auto phase = tx.processRequestHeaders();
            modsecurity::ModSecurityIntervention it{};
            tx.intervention(&it);
            std::cout << '\t' << method << ':' << uri << ':' << header << ':' << phase << ':' << it.disruptive << ':' << it.status;
            if (it.url) free(it.url);
            if (it.log) free(it.log);
        }
        std::cout << '\n';
    }
    modsecurity::RulesSet invalid;
    std::cerr << "unknown transformation accepted=" <<
        (invalid.load("SecRule REQUEST_METHOD \"@streq apple\" \"id:27903,phase:1,t:base64DecodeMissing\"") >= 0) << '\n';
}
