// Pristine local v3.0.17 public API; no modified oracle or network traffic.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <stdexcept>
#include <string>

static void hex(const std::string &value) {
    const char *digits = "0123456789abcdef";
    for (unsigned char c : value) std::cout << digits[c >> 4] << digits[c & 15];
}
int main(int argc, char **argv) {
    try {
        if (argc != 2) throw std::runtime_error("missing profile");
        modsecurity::ModSecurity engine;
        std::cerr << engine.whoAmI() << '\n';
        modsecurity::RulesSet rules;
        const auto loaded = rules.loadFromUri(argv[1]);
        std::cerr << "LOAD\t" << loaded << '\t' << rules.m_parserError.str() << '\n';
        if (loaded < 0) return 1;
        std::cout << "CONFIG\t" << (rules.m_secResponseBodyAccess == modsecurity::RulesSetProperties::TrueConfigBoolean ? "true" : "false") << '\t' << rules.m_responseBodyLimit.m_value << '\n';
        std::string line;
        while (std::getline(std::cin, line)) {
            const auto first = line.find('\t'), second = line.find('\t', first + 1);
            if (first == std::string::npos || second == std::string::npos || line.find('\t', second+1) != std::string::npos) throw std::runtime_error("expected name, MIME, length");
            const auto name = line.substr(0, first), mime = line.substr(first+1, second-first-1), number = line.substr(second+1);
            size_t used = 0;
            const auto size = std::stoul(number, &used);
            if (used != number.size() || size > 524289) throw std::runtime_error("invalid fixture length");
            const std::string pattern = mime == "application/json" ? "{\"fruit\":\"pear\"}"
                : mime == "text/xml" ? "<fruit>pear</fruit>"
                : mime == "text/html" ? "<p>pear</p>" : "pear ";
            std::string body;
            for (size_t i=0; i<size; ++i) body += pattern[i % pattern.size()];
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            if (tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80) != 1 || tx.processURI("/fruit", "GET", "1.1") != 1) throw std::runtime_error("initial phase failed");
            tx.addRequestHeader("Host", "fruit.invalid");
            tx.addRequestHeader("User-Agent", "Local compatibility check");
            tx.addRequestHeader("Accept", "*/*");
            const auto p1 = tx.processRequestHeaders();
            const auto p2 = tx.processRequestBody();
            if (mime != "-") tx.addResponseHeader("Content-Type", mime);
            const auto p3 = tx.processResponseHeaders(200, "HTTP/1.1");
            const auto append = tx.appendResponseBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
            modsecurity::ModSecurityIntervention intervention{};
            modsecurity::intervention::clean(&intervention);
            const bool active = tx.intervention(&intervention);
            std::cout << "SUBMIT\t" << name << '\t' << tx.getResponseBodyLength() << '\t' << (active ? intervention.status : 0) << '\n';
            modsecurity::intervention::free(&intervention);
            std::cerr << "APPEND\t" << name << '\t' << append << '\n';
            const auto p4 = tx.processResponseBody();
            const auto p5 = tx.processLogging();
            std::cout << "PHASE\t" << name << '\t' << (p1==1 ? "true" : "false") << '\t' << (p2==1 ? "true" : "false") << '\t' << (p3==1 ? "true" : "false") << '\t' << (p4==1 ? "true" : "false") << '\t' << (p5==1 ? "true" : "false") << '\n';
            for (const auto *variable : {"RESPONSE_BODY", "TX:outbound_anomaly_score"}) {
                auto value = std::string(variable) == "RESPONSE_BODY"
                    ? tx.m_variableResponseBody.resolveFirst()
                    : std::string(variable) == "RESPONSE_CONTENT_LENGTH"
                    ? tx.m_variableResponseContentLength.resolveFirst()
                    : tx.m_collections.m_tx_collection->resolveFirst("outbound_anomaly_score");
                std::cout << "VALUE\t" << name << '\t' << variable << '\t';
                if (value) hex(*value); else std::cout << '-';
                std::cout << '\n';
            }
            for (const auto &message : tx.m_rulesMessages) std::cout << "MESSAGE\t" << name << '\t' << message.m_rule.m_ruleId << '\n';
        }
        return 0;
    } catch (const std::exception &error) {
        std::cerr << error.what() << '\n'; return 2;
    }
}
