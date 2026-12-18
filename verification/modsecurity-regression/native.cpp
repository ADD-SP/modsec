// Offline v3.0.17 public API client. Only admit inert inputs in paired.py.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/debug_log.h>
#include <modsecurity/audit_log.h>
#include <cstdlib>
#include <fstream>
#include <algorithm>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

std::string hex(const std::string &s) {
    const char *digits = "0123456789abcdef";
    std::string out;
    for (unsigned char c : s) { out += digits[c >> 4]; out += digits[c & 15]; }
    return out;
}
std::string unhex(const std::string &s) {
    if (s.size() % 2) throw std::runtime_error("odd hex");
    std::string out;
    for (size_t i=0; i<s.size(); i+=2) {
        auto digit=[](char c) { if(c>='0'&&c<='9') return c-'0'; if(c>='a'&&c<='f') return c-'a'+10; throw std::runtime_error("invalid hex"); };
        out += static_cast<char>(digit(s[i])*16+digit(s[i+1]));
    }
    return out;
}
std::string field() { std::string s; if (!std::getline(std::cin,s)) throw std::runtime_error("truncated frame"); return s; }
int count() { auto s=field(); size_t end; int n=std::stoi(s,&end); if(end!=s.size()||n<0||n>100000) throw std::runtime_error("count range"); return n; }
class Debug final : public modsecurity::debug_log::DebugLog {
 public:
    std::string text;
    int getDebugLogLevel() override { return 9; }
    void write(int level, const std::string &message) override { text += "["+std::to_string(level)+"] "+message+"\n"; }
    void write(int level, const std::string &id, const std::string &uri, const std::string &message) override { text += "["+id+"] ["+uri+"] ["+std::to_string(level)+"] "+message+"\n"; }
};
void server_log(void *data, const void *msg) { *static_cast<std::string *>(data) += std::string(static_cast<const char *>(msg))+"\n"; }
int main(int argc, char **argv) try {
    const bool full = argc == 2 && std::string(argv[1]) == "--full-observations";
    auto source_name=unhex(field());
    int n=count(); std::string source; for(int i=0;i<n;++i) source+=unhex(field())+"\n";
    auto method=unhex(field()), uri=unhex(field()), version=unhex(field());
    auto client=unhex(field()); int client_port=count(); auto server=unhex(field()); int server_port=count();
    using Headers=std::vector<std::pair<std::string,std::string>>;
    auto headers=[] { Headers h; int n=count(); for(int i=0;i<n;++i) { auto k=unhex(field()); auto v=unhex(field()); h.emplace_back(k,v); } return h; };
    auto request_headers=headers(); auto body=unhex(field()); auto response_headers=headers(); auto response_body=unhex(field()), protocol=unhex(field());
    modsecurity::ModSecurity engine; engine.setConnectorInformation("ModSecurity-regression v0.0.1-alpha (ModSecurity regression test utility)"); engine.setServerLogCb(server_log);
    auto *debug=new Debug; modsecurity::RulesSet rules(debug);
    rules.load("SecDebugLogLevel 9");
    std::cout << "runtime\t" << hex(engine.whoAmI()) << "\n";
    int loaded=rules.load(source.c_str(),source_name); std::cout << "load\t" << loaded << "\t" << hex(rules.getParserError()) << "\n";
    std::string logs;
    if(loaded>=0) {
        modsecurity::Transaction tx(&engine,&rules,&logs); int status=200;
        if(full && !rules.m_auditLog->m_path1.empty()) {
            std::ofstream clear(rules.m_auditLog->m_path1, std::ios::trunc);
            if(!clear) throw std::runtime_error("cannot clear audit destination");
        }
        auto action=[&](const char *phase,int returned,bool poll=true) {
            modsecurity::ModSecurityIntervention it{}; it.status=200;
            bool active=poll && tx.intervention(&it); if(active && it.status) status=it.status;
            std::cout << "stage\t" << phase << "\t" << returned << "\t" << (active?it.status:0) << "\t" << hex(it.url?it.url:"") << "\n";
            if(full) {
                std::cout << "intervention\t" << phase << "\t" << (active ? 1 : 0) << "\t" << it.pause << "\t" << it.disruptive << "\t" << hex(it.log ? it.log : "") << "\n";
                std::cout << "host_body\t" << phase << "\trequest\t" << hex(tx.m_requestBody.str()) << "\n";
                std::cout << "host_body\t" << phase << "\tresponse\t" << hex(tx.m_responseBody.str()) << "\n";
                auto observe_headers = [&](const char *side, const modsecurity::AnchoredSetVariable &headers) {
                    std::vector<std::pair<std::string,std::string>> values;
                    for(const auto &h : headers) values.emplace_back(h.second->getKey(), h.second->getValue());
                    std::sort(values.begin(), values.end());
                    for(const auto &h : values) std::cout << "host_header\t" << phase << "\t" << side << "\t" << hex(h.first) << "\t" << hex(h.second) << "\n";
                };
                observe_headers("request",tx.m_variableRequestHeaders);
                observe_headers("response",tx.m_variableResponseHeaders);
                std::cout << "metadata_snapshot\t" << phase << "\n";
                for(const auto &m : tx.m_rulesMessages) {
                    std::cout << "message_metadata\t" << phase << "\t" << m.m_rule.m_ruleId << "\t" << m.m_severity << "\t" << hex(m.m_rule.m_ver) << "\t" << hex(m.m_rule.m_rev) << "\t" << m.m_rule.m_accuracy << "\t" << m.m_rule.m_maturity << "\n";
                }
            }
            if(it.log) logs+=it.log;
            free(it.url); free(it.log);
        };
        action("connection",tx.processConnection(client.c_str(),client_port,server.c_str(),server_port));
        action("uri",tx.processURI(uri.c_str(),method.c_str(),version.c_str()));
        for(auto &h:request_headers) tx.addRequestHeader(h.first.c_str(),h.second.c_str());
        action("request_headers",tx.processRequestHeaders());
        tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()),body.size());
        action("request_body",tx.processRequestBody());
        for(auto &h:response_headers) tx.addResponseHeader(h.first.c_str(),h.second.c_str());
        action("response_headers",tx.processResponseHeaders(status,protocol));
        tx.appendResponseBody(reinterpret_cast<const unsigned char *>(response_body.data()),response_body.size());
        action("response_body",tx.processResponseBody());
        action("logging",tx.processLogging(),false);
        std::cout << "status\t" << status << "\n";
        for(const auto &m:tx.m_rulesMessages) {
            std::string tags; bool first=true; for(const auto &tag:m.m_tags) { if(!first) tags += ","; first=false; tags += hex(tag); }
            std::cout << "message\t" << m.getPhase() << ":" << m.m_rule.m_ruleId << ":" << (m.m_isDisruptive ? 1 : 0) << ":" << hex(m.m_message) << ":" << hex(m.m_data) << ":" << tags << "\n";
        }
    }
    // Upstream getAuditLogContent("") returns empty. No audit destination is
    // admitted by this client; never read a path supplied by arbitrary rules.
    if (!full && !rules.m_auditLog->m_path1.empty()) throw std::runtime_error("audit destination outside admitted contract");
    if(full) std::cout << "audit_destination\t" << hex(rules.m_auditLog->m_path1) << "\n";
    std::string audit;
    if(full && !rules.m_auditLog->m_path1.empty()) {
        std::ifstream file(rules.m_auditLog->m_path1, std::ios::binary);
        if(!file) throw std::runtime_error("cannot read audit destination");
        audit.assign(std::istreambuf_iterator<char>(file), std::istreambuf_iterator<char>());
    }
    std::cout << "audit\t" << hex(audit) << "\n";
    std::cout << "debug\t" << hex(debug->text) << "\nerror\t" << hex(logs) << "\n";
    return 0;
} catch(const std::exception &e) { std::cerr << e.what() << "\n"; return 2; }
