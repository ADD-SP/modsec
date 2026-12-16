#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>

std::string hex(const std::string &bytes) {
    std::ostringstream output;
    for (unsigned char byte : bytes) {
        output << std::hex << std::setw(2) << std::setfill('0')
               << static_cast<unsigned>(byte);
    }
    return output.str();
}

struct Fixture {
    const char *name;
    const char *uri;
    const char *body;
};

int main(int argc, char **argv) {
    if (argc != 2) {
        return 2;
    }
    modsecurity::ModSecurity engine;
    std::cout << "engine=" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) {
        std::cerr << rules.getParserError();
        return 3;
    }

    const Fixture fixtures[] = {
        {"no-args", "/fruit", ""},
        {"empty-query", "/fruit?", ""},
        {"present-empty-name-value", "/fruit?=", ""},
        {"query-nine", "/fruit?fruit=pear", ""},
        {"form-nine", "/fruit", "fruit=pear"},
    };
    for (const auto &fixture : fixtures) {
        const std::string body(fixture.body);
        std::cout << "case=" << fixture.name << " uri=" << fixture.uri
                  << " body=" << fixture.body << '\n';
        modsecurity::Transaction transaction(&engine, &rules, nullptr);
        std::cout << "uri_rc="
                  << transaction.processURI(fixture.uri, "POST", "1.1") << '\n';
        transaction.addRequestHeader(
            "Content-Type", "application/x-www-form-urlencoded");
        transaction.addRequestHeader(
            "Content-Length", std::to_string(body.size()));
        std::cout << "headers_rc=" << transaction.processRequestHeaders() << '\n';
        std::cout << "append_rc=" << transaction.appendRequestBody(
            reinterpret_cast<const unsigned char *>(body.data()), body.size()) << '\n';
        std::cout << "body_rc=" << transaction.processRequestBody() << '\n';
        for (const auto &message : transaction.m_rulesMessages) {
            std::cout << "rule=" << message.m_rule.m_ruleId
                      << " message_hex=" << hex(message.m_message)
                      << " data_len=" << message.m_data.size()
                      << " data_hex=" << hex(message.m_data) << '\n';
        }
    }
}
