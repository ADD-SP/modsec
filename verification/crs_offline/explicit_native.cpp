// Offline explicit-byte client. Only public, unmodified v3.0.17 APIs are used.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <cstdint>
#include <iostream>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

static std::string hex(const std::string &s) {
    static const char *digits = "0123456789abcdef";
    std::string out;
    for (unsigned char c : s) { out += digits[c >> 4]; out += digits[c & 15]; }
    return out;
}
static uint32_t number() {
    unsigned char b[4];
    if (!std::cin.read(reinterpret_cast<char *>(b), 4)) throw std::runtime_error("truncated number");
    return (uint32_t(b[0]) << 24) | (uint32_t(b[1]) << 16) | (uint32_t(b[2]) << 8) | b[3];
}
static std::string bytes() {
    auto n = number();
    if (n > 16 * 1024 * 1024) throw std::runtime_error("field too large");
    std::string s(n, '\0');
    if (n && !std::cin.read(s.data(), n)) throw std::runtime_error("truncated field");
    return s;
}
static std::vector<std::pair<std::string, std::string>> headers() {
    auto n = number();
    if (n > 10000) throw std::runtime_error("too many headers");
    std::vector<std::pair<std::string, std::string>> out;
    for (uint32_t i=0; i<n; ++i) { auto k=bytes(); auto v=bytes(); out.emplace_back(k,v); }
    return out;
}
static void callback(void *, const void *value) {
    if (!value) { std::cout << "CALLBACK\tnull\n"; return; }
    const auto &m = *static_cast<const modsecurity::RuleMessage *>(value);
    std::cout << "CALLBACK\t" << m.m_transaction.m_id << "\t" << m.getPhase()
              << "\t" << m.m_rule.m_ruleId << "\t" << hex(modsecurity::RuleMessage::log(m)) << "\n";
}
static void phase(uint32_t ordinal, modsecurity::Transaction &tx, const char *name, int rc) {
    modsecurity::ModSecurityIntervention i{};
    modsecurity::intervention::clean(&i);
    const bool active = tx.intervention(&i);
    std::cout << "PHASE\t" << ordinal << "\t" << tx.m_id << "\t" << name << "\t" << rc
              << "\t" << active << "\t" << i.status << "\t" << i.pause << "\t" << i.disruptive
              << "\t" << (i.url ? hex(i.url) : "-") << "\t" << (i.log ? hex(i.log) : "-") << "\n";
    modsecurity::intervention::free(&i);
    size_t position=0;
    for (const auto &m : tx.m_rulesMessages) {
        std::cout << "MESSAGE\t" << ordinal << "\t" << m.m_transaction.m_id << "\t" << name
                  << "\t" << position++ << "\t" << m.m_rule.m_ruleId << "\t" << m.getPhase()
                  << "\t" << hex(modsecurity::RuleMessage::log(m)) << "\n";
    }
    std::cout << "STORED\t" << ordinal << "\t" << tx.m_id << "\t" << name
              << "\t" << position << "\t";
    position = 0;
    for (const auto &m : tx.m_rulesMessages) {
        if (position++) std::cout << ",";
        std::cout << m.m_rule.m_ruleId;
    }
    std::cout << "\n";
}
int main(int argc, char **argv) {
    try {
        if (argc != 2) throw std::runtime_error("explicit profile file required");
        char magic[4];
        if (!std::cin.read(magic,4) || (std::string(magic,4)!="MEX1" && std::string(magic,4)!="MEX2")) throw std::runtime_error("invalid magic");
        const bool request_prefix = std::string(magic,4)=="MEX2";
        const auto count=number();
        if (!count || count>10000) throw std::runtime_error("invalid transaction count");
        modsecurity::ModSecurity engine;
        std::cout << "VERSION\t" << hex(engine.whoAmI()) << "\n";
        engine.setConnectorInformation("explicit-offline/1");
        engine.setServerLogCb(callback, modsecurity::RuleMessageLogProperty);
        modsecurity::RulesSet rules;
        const int loaded=rules.loadFromUri(argv[1]);
        std::cout << "LOAD\t" << loaded << "\t" << hex(rules.m_parserError.str()) << "\n";
        if (loaded<0) return 1;
        // ConfigValue's unset zero is not an effective native default: preserve unset.
        std::cout << "CONFIG\trule_engine_mode\t";
        if (rules.m_secRuleEngine == modsecurity::RulesSetProperties::PropertyNotSetRuleEngine) std::cout << "unset";
        else std::cout << static_cast<int>(rules.m_secRuleEngine); // Off=0, On=1, DetectionOnly=2.
        std::cout << "\n";
        auto access = [](const char *name, auto value) {
            std::cout << "CONFIG\t" << name << "\t";
            if (value == modsecurity::RulesSetProperties::PropertyNotSetConfigBoolean) std::cout << "unset";
            else std::cout << (value == modsecurity::RulesSetProperties::TrueConfigBoolean);
            std::cout << "\n";
        };
        access("request_body_access", rules.m_secRequestBodyAccess);
        access("response_body_access", rules.m_secResponseBodyAccess);
        auto config = [](const char *name, const auto &value) {
            std::cout << "CONFIG\t" << name << "\t";
            if (value.m_set) std::cout << value.m_value; else std::cout << "unset";
            std::cout << "\n";
        };
        config("request_body_limit", rules.m_requestBodyLimit);
        config("request_body_no_files_limit", rules.m_requestBodyNoFilesLimit);
        config("response_body_limit", rules.m_responseBodyLimit);
        config("json_depth_limit", rules.m_requestBodyJsonDepthLimit);
        config("arguments_limit", rules.m_argumentsLimit);
        config("pcre_match_limit", rules.m_pcreMatchLimit);
        for (uint32_t ordinal=0; ordinal<count; ++ordinal) {
            auto method=bytes(), uri=bytes(), protocol=bytes();
            auto remote=bytes(), remote_port=bytes(), server=bytes(), server_port=bytes();
            auto request_headers=headers(); auto body=bytes();
            uint32_t status=0; std::string response_protocol, response_body;
            std::vector<std::pair<std::string,std::string>> response_headers;
            if (!request_prefix) { status=number(); response_protocol=bytes(); response_headers=headers(); response_body=bytes();
                if (status<100 || status>599) throw std::runtime_error("invalid status"); }
            // Python validates all NUL-terminated public API arguments before dispatch.
            auto label="explicit-"+std::to_string(ordinal);
            modsecurity::Transaction tx(&engine,&rules,label.c_str(),nullptr);
            std::cout << "TX\t" << ordinal << "\t" << tx.m_id << "\n";
            phase(ordinal,tx,"CONNECTION",tx.processConnection(remote.c_str(),std::stoi(remote_port),server.c_str(),std::stoi(server_port)));
            auto version=protocol.substr(5); // ingress accepts only HTTP/<numeric>.
            auto rc=tx.processURI(uri.c_str(),method.c_str(),version.c_str());
            std::cout << "URI\t" << ordinal << "\t" << rc << "\n";
            for (const auto &h : request_headers) std::cout << "ADD_REQUEST_HEADER\t" << ordinal << "\t"
                << tx.addRequestHeader(reinterpret_cast<const unsigned char *>(h.first.data()),h.first.size(),reinterpret_cast<const unsigned char *>(h.second.data()),h.second.size()) << "\n";
            phase(ordinal,tx,"REQUEST_HEADERS",tx.processRequestHeaders());
            std::cout << "APPEND_REQUEST_BODY\t" << ordinal << "\t" << tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()),body.size()) << "\n";
            phase(ordinal,tx,"REQUEST_BODY",tx.processRequestBody());
            if (request_prefix) { std::cout << "PREFIX_END\t" << ordinal << "\t" << tx.m_id << "\n"; continue; }
            for (const auto &h : response_headers) std::cout << "ADD_RESPONSE_HEADER\t" << ordinal << "\t"
                << tx.addResponseHeader(reinterpret_cast<const unsigned char *>(h.first.data()),h.first.size(),reinterpret_cast<const unsigned char *>(h.second.data()),h.second.size()) << "\n";
            phase(ordinal,tx,"RESPONSE_HEADERS",tx.processResponseHeaders(status,response_protocol));
            std::cout << "APPEND_RESPONSE_BODY\t" << ordinal << "\t" << tx.appendResponseBody(reinterpret_cast<const unsigned char *>(response_body.data()),response_body.size()) << "\n";
            phase(ordinal,tx,"RESPONSE_BODY",tx.processResponseBody());
            phase(ordinal,tx,"LOGGING",tx.processLogging());
            for (const auto *name : {"crs_setup_version", "blocking_paranoia_level", "detection_paranoia_level",
                    "inbound_anomaly_score_threshold", "outbound_anomaly_score_threshold",
                    "sampling_percentage", "inbound_anomaly_score", "outbound_anomaly_score"}) {
                auto value = tx.m_collections.m_tx_collection->resolveFirst(name);
                std::cout << "TX_VALUE\t" << ordinal << "\t" << tx.m_id << "\t" << name << "\t"
                          << (value ? hex(*value) : "-") << "\n";
            }
            std::cout << "END\t" << ordinal << "\t" << tx.m_id << "\n";
        }
        if (std::cin.peek()!=EOF) throw std::runtime_error("trailing bytes");
        return 0;
    } catch (const std::exception &e) { std::cerr << "ERROR\t" << e.what() << "\n"; return 2; }
}
