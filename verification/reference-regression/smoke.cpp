#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <fstream>
#include <string>
#include <vector>
#include <cstdlib>
#include <sstream>
#include <unistd.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/debug_log.h>
#include <unistd.h>
#include <cerrno>

static void log_message(void *data, const void *message) {
    if (!message) return;
    const std::string text(static_cast<const char *>(message));
    auto *stream = static_cast<std::string *>(data);
    if (stream) { *stream += text; *stream += '\n'; }
}

static void rule_message(void *, const void *message) {
    if (!message) return;
    const auto *rule = static_cast<const modsecurity::RuleMessage *>(message);
    const std::string text = modsecurity::RuleMessage::log(*rule);
    static const char hex[] = "0123456789abcdef";
    std::string encoded;
    encoded.reserve(text.size() * 2);
    for (unsigned char byte : text) {
        encoded.push_back(hex[byte >> 4]);
        encoded.push_back(hex[byte & 15]);
    }
    std::cout << "log\t" << rule->m_rule.m_ruleId << '\t' << rule->getPhase()
              << '\t' << (rule->m_isDisruptive ? 1 : 0) << '\t' << encoded << '\n';
}

// Keep debug output distinct from the connector/server log. v3.0.17 exposes
// this synchronous callback through the public DebugLog interface.
class CapturedDebugLog final : public modsecurity::debug_log::DebugLog {
 public:
    CapturedDebugLog() { setDebugLogLevel(9); }
    void write(int level, const std::string& message) override {
        output += "[" + std::to_string(level) + "] " + message + "\n";
    }
    void write(int level, const std::string& id, const std::string& uri,
               const std::string& message) override {
        output += "[" + id + "] [" + uri + "] [" + std::to_string(level) + "] " + message + "\n";
    }
    std::string output;
};

static std::string hex_decode(const std::string& s) {
    if (s.size() % 2) throw std::runtime_error("odd hex field");
    std::string out; out.reserve(s.size());
    for (size_t i=0;i<s.size();i+=2) {
        auto digit=[](char c)->int { if(c>='0'&&c<='9')return c-'0'; if(c>='a'&&c<='f')return c-'a'+10; if(c>='A'&&c<='F')return c-'A'+10; return -1; };
        int a=digit(s[i]), b=digit(s[i+1]); if(a<0||b<0) throw std::runtime_error("invalid hex field");
        out.push_back(static_cast<char>((a<<4)|b));
    }
    return out;
}
static std::string field() { std::string s; if(!std::getline(std::cin,s)) throw std::runtime_error("truncated frame"); return hex_decode(s); }
int main() try {
    // Frame: rules, method, URI, version, client IP/port, server IP/port, then headers.
    std::string count; if(!std::getline(std::cin,count)) throw std::runtime_error("missing rule count"); size_t nr=std::stoul(count); std::string rules_text;
    for(size_t i=0;i<nr;i++) rules_text += field()+"\n";
    std::string method=field(), uri=field(), protocol=field(), client_ip=field();
    if(!std::getline(std::cin,count)) throw std::runtime_error("missing client port"); int client_port=std::stoi(count);
    std::string server_ip=field(); if(!std::getline(std::cin,count)) throw std::runtime_error("missing server port"); int server_port=std::stoi(count);
    if(!std::getline(std::cin,count)) throw std::runtime_error("missing header count"); size_t nh=std::stoul(count);
    std::vector<std::pair<std::string,std::string>> headers;
    for(size_t i=0;i<nh;i++) { auto name=field(); auto value=field(); headers.emplace_back(std::move(name),std::move(value)); }
    if(!std::getline(std::cin,count)) throw std::runtime_error("missing body chunk count"); size_t nb=std::stoul(count);
    std::vector<std::string> body; for(size_t i=0;i<nb;i++) body.push_back(field());
    if(!std::getline(std::cin,count)) throw std::runtime_error("missing response status"); int response_status=std::stoi(count); if(response_status<100 || response_status>999) throw std::runtime_error("invalid response status"); if(!std::getline(std::cin,count)) throw std::runtime_error("missing response header count"); size_t nrh=std::stoul(count);
    std::vector<std::pair<std::string,std::string>> response_headers;
    for(size_t i=0;i<nrh;i++) { auto name=field(); auto value=field(); response_headers.emplace_back(std::move(name),std::move(value)); }
    if(!std::getline(std::cin,count)) throw std::runtime_error("missing response body chunk count"); size_t nrb=std::stoul(count);
    std::vector<std::string> response_body; for(size_t i=0;i<nrb;i++) response_body.push_back(field());
    // Includes are resolved relative to the loaded configuration file, not
    // the process working directory. Keep this transient adapter file beside
    // the source fixture so original relative Include paths retain meaning.
    std::string path_template=".modsec-reference-rules-XXXXXX";
    std::vector<char> path_buffer(path_template.begin(),path_template.end());
    path_buffer.push_back('\0');
    int path_fd=mkstemp(path_buffer.data());
    if(path_fd<0) throw std::runtime_error("rules temporary file creation failed");
    const std::string path(path_buffer.data());
    if(close(path_fd)<0) { std::remove(path.c_str()); throw std::runtime_error("rules temporary file close failed"); }
    { std::ofstream f(path,std::ios::binary|std::ios::trunc); f.write(rules_text.data(),rules_text.size()); f.close(); if(!f) { std::remove(path.c_str()); throw std::runtime_error("rules write failed"); } }
    modsecurity::ModSecurity engine; engine.setConnectorInformation("modsec-reference-regression/0.2");
    std::string transaction_log;
    const char *mode = std::getenv("MODSEC_REFERENCE_LOG_MODE");
    if (mode && std::string(mode) == "rule_message")
        engine.setServerLogCb(rule_message, modsecurity::RuleMessageLogProperty);
    else
        engine.setServerLogCb(log_message);
    auto *debug_log = new CapturedDebugLog();
    modsecurity::RulesSet rules(debug_log); int load_result=rules.loadFromUri(path.c_str());
    std::remove(path.c_str());
    if(load_result<0) {
        // RulesSet exposes the parser's actual diagnostic through its public API.
        // Keep it separate from transaction observations and preserve it verbatim.
        throw std::runtime_error("reference rejected fixture rules; parser_error=" + rules.getParserError());
    }
    modsecurity::Transaction tx(&engine,&rules,nullptr, &transaction_log);
    if(tx.processConnection(client_ip.c_str(),client_port,server_ip.c_str(),server_port)<0 || tx.processURI(uri.c_str(),method.c_str(),protocol.c_str())<0) throw std::runtime_error("request setup failed");
    for(const auto& h:headers) if(tx.addRequestHeader(h.first,h.second)<0) throw std::runtime_error("request header rejected");
    auto observe=[&](const char *stage, int rc) {
        modsecurity::ModSecurityIntervention in{}; bool has=tx.intervention(&in);
        std::cout << stage << '\t' << rc << '\t' << (has ? 1 : 0) << '\t'
                  << (has ? in.status : 0) << '\t' << (has && in.url ? in.url : "") << '\n';
    };
    // Separate call ledger makes omission explicit; it never fills in an
    // absent call with a synthetic Continue. processLogging is void in this API.
    auto call=[&](const char *stage, bool invoked, int rc) {
        std::cout << "phase_call\t" << stage << '\t' << (invoked ? "called" : "omitted")
                  << '\t' << (invoked ? std::to_string(rc) : "") << '\t'
                  << (invoked ? "available" : "unavailable") << '\n';
    };
    int qh=tx.processRequestHeaders(); observe("request_headers", qh); call("request_headers", true, qh);
    for(const auto& chunk:body) if(tx.appendRequestBody(reinterpret_cast<const unsigned char*>(chunk.data()),chunk.size())<0) throw std::runtime_error("request body append failed");
    if(!body.empty()) { int qb=tx.processRequestBody(); observe("request_body",qb); call("request_body", true, qb); }
    else call("request_body", false, 0);
    for(const auto& h:response_headers) if(tx.addResponseHeader(h.first,h.second)<0) throw std::runtime_error("response header rejected");
    int rh=tx.processResponseHeaders(response_status,"HTTP/1.1"); observe("response_headers",rh); call("response_headers", true, rh);
    for(const auto& chunk:response_body) if(tx.appendResponseBody(reinterpret_cast<const unsigned char*>(chunk.data()),chunk.size())<0) throw std::runtime_error("response body append failed");
    int rb=tx.processResponseBody(); observe("response_body",rb); call("response_body", true, rb);
    tx.processLogging();
    std::cout << "phase_call\tlogging\tcalled\t\tunavailable\n";
    static const char hex[] = "0123456789abcdef";
    std::string encoded; for (unsigned char byte : transaction_log) { encoded.push_back(hex[byte >> 4]); encoded.push_back(hex[byte & 15]); }
    std::cout << "server_log\t" << encoded << '\n';
    encoded.clear();
    for (unsigned char byte : debug_log->output) { encoded.push_back(hex[byte >> 4]); encoded.push_back(hex[byte & 15]); }
    std::cout << "debug_log\t" << encoded << '\n';
    return 0;
} catch(const std::exception& e) { std::cerr << e.what() << "\n"; return 2; }
