#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <stdexcept>
static std::string read(const std::string& path) {
    std::ifstream f(path, std::ios::binary);
    if (!f) throw std::runtime_error("cannot open fixture");
    std::ostringstream o; o << f.rdbuf(); return o.str();
}
static void stage(modsecurity::Transaction& tx, const char* name, int rc) {
    modsecurity::ModSecurityIntervention i{};
    modsecurity::intervention::clean(&i);
    const bool hit = tx.intervention(&i);
    std::cout << "HOST " << name << " rc=" << rc << " intervention=" << hit << " status=" << i.status << "\n";
    if (rc != 1 || hit) throw std::runtime_error("unexpected host result");
    modsecurity::intervention::free(&i);
}
int main(int argc, char** argv) {
    if (argc != 2) return 2;
    const std::string p = argv[1];
    modsecurity::ModSecurity m;
    modsecurity::RulesSet rules;
    std::cout << "VERSION " << m.whoAmI() << "\n";
    const int loaded = rules.loadFromUri((p + "/rules.conf").c_str());
    std::cout << "LOAD " << loaded << " " << rules.getParserError() << "\n";
    if (loaded < 0) return 3;
    for (const std::string name : {"garden", "quoted", "parameters", "empty", "single", "fresh", "garden"}) {
        const bool fresh = name == "fresh";
        const auto body = fresh ? std::string() : read(p + "/" + name + ".body");
        std::cout << "CASE " << name << " bytes=" << body.size() << "\n";
        modsecurity::Transaction tx(&m, &rules, nullptr);
        stage(tx, "connection", tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80));
        stage(tx, "uri", tx.processURI("/garden", fresh ? "GET" : "POST", "1.1"));
        if (!fresh) {
            stage(tx, "type", tx.addRequestHeader("Content-Type", read(p + "/" + name + ".type")));
            stage(tx, "length", tx.addRequestHeader("Content-Length", std::to_string(body.size())));
        }
        stage(tx, "request_headers", tx.processRequestHeaders());
        if (!fresh) stage(tx, "append", tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()), body.size()));
        stage(tx, "request_body", tx.processRequestBody());
        stage(tx, "response_headers", tx.processResponseHeaders(200, "HTTP/1.1"));
        stage(tx, "response_body", tx.processResponseBody());
        stage(tx, "logging", tx.processLogging());
        for (const auto& rm : tx.m_rulesMessages) {
            std::cout << "MESSAGE " << rm.m_rule.m_ruleId << " " << rm.m_message << " " << rm.m_data << "\n";
        }
    }
}
