#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <string>
#include <cstdint>
#include <iomanip>
#include <sstream>
#include <stdexcept>
#include <algorithm>
#include <filesystem>
#include <fstream>
#include <chrono>
#include <unistd.h>
#include <openssl/sha.h>

// processURI accepts a version payload and unconditionally prefixes HTTP/ when
// constructing REQUEST_PROTOCOL. Preserve FTW's token as far as that public
// API permits: remove only its conventional HTTP/ prefix. Nonstandard tokens
// are passed through verbatim instead of being rejected by this adapter.
static std::string apiVersion(const std::string &token) {
    static const std::string prefix = "HTTP/";
    if (token.compare(0, prefix.size(), prefix) == 0) return token.substr(prefix.size());
    return token;
}

// Binary stdin protocol: MRQ3 carries destination plus response; MRQ4 destination only.
// Length-prefixed fields preserve embedded NUL bytes.
static bool readU32(uint32_t &n) { unsigned char b[4]; if (!std::cin.read(reinterpret_cast<char*>(b),4)) return false; n=(uint32_t(b[0])<<24)|(uint32_t(b[1])<<16)|(uint32_t(b[2])<<8)|b[3]; return true; }
static bool readBytes(std::string &s) { uint32_t n; if (!readU32(n)) return false; s.resize(n); return n == 0 || bool(std::cin.read(s.data(), n)); }
static void logCallback(void *, const void *value) {
    if (value == nullptr) { std::cout << "log\tnull\n"; return; }
    const auto &message = *static_cast<const modsecurity::RuleMessage *>(value);
    const std::string raw = modsecurity::RuleMessage::log(message);
    std::cout << "log\t" << message.m_rule.m_ruleId << "\tphase=" << message.getPhase()
              << "\ttx=" << message.m_transaction.m_id << "\tbytes=";
    for (unsigned char byte : raw) std::cout << std::hex << std::setw(2) << std::setfill('0')
                                             << static_cast<unsigned>(byte);
    std::cout << std::dec << "\n";
}
static std::string fruitHex(const std::string &value) {
    const char *digits="0123456789abcdef";
    std::string out;
    for (unsigned char c : value) { out += digits[c >> 4]; out += digits[c & 15]; }
    return out;
}
static std::string loadInstance;
static std::string sha256File(const std::filesystem::path &path, uint64_t &length) {
    std::ifstream in(path, std::ios::binary);
    if (!in) throw std::runtime_error("cannot read profile evidence file");
    SHA256_CTX ctx; SHA256_Init(&ctx); length=0; char buffer[8192];
    while (in) { in.read(buffer,sizeof(buffer)); auto n=in.gcount(); if(n>0){SHA256_Update(&ctx,buffer,static_cast<size_t>(n));length+=static_cast<uint64_t>(n);} }
    if (!in.eof()) throw std::runtime_error("profile evidence read failed");
    unsigned char digest[SHA256_DIGEST_LENGTH]; SHA256_Final(digest,&ctx);
    std::ostringstream out; for(unsigned char b:digest) out<<std::hex<<std::setw(2)<<std::setfill('0')<<unsigned(b);
    return out.str();
}
// Additive observation of the actual public lifecycle-call return value.
// This is deliberately separate from the older request aggregate projection.
static void phaseResult(uint32_t stage, const std::string &transaction,
                        const char *phase, bool called, int result) {
    std::cout << "PHASE\t" << stage << "\tnative.m_id\t" << transaction << "\t"
              << phase << "\t" << (called ? std::to_string(result) : "unavailable") << "\n";
}
static int processRequest(modsecurity::ModSecurity &engine, modsecurity::RulesSet &rules, uint32_t stage, const char *initial_magic=nullptr) {
    char magic[4]; std::string method,uri,version;
    if ((initial_magic ? (std::copy(initial_magic, initial_magic+4, magic), false) : !std::cin.read(magic,4)) || (std::string(magic,4)!="MRQ1" && std::string(magic,4)!="MRQ2" && std::string(magic,4)!="MRQ3" && std::string(magic,4)!="MRQ4") || !readBytes(method) || !readBytes(uri) || !readBytes(version)) { std::cerr << "invalid_frame\n"; return 2; }
    const std::string frame_type(magic,4);
    const bool framed_response = frame_type=="MRQ2" || frame_type=="MRQ3";
    std::string dest_addr="127.0.0.1"; uint32_t dest_port=80;
    if (frame_type=="MRQ3" || frame_type=="MRQ4") {
        std::string port;
        if (!readBytes(dest_addr) || !readBytes(port)) { std::cerr << "invalid_connection_frame\n"; return 2; }
        if (!port.empty()) {
            try { size_t used=0; unsigned long parsed=std::stoul(port,&used); if (used!=port.size() || parsed>65535) throw std::invalid_argument("port"); dest_port=static_cast<uint32_t>(parsed); }
            catch (...) { std::cerr << "invalid_destination_port\n"; return 2; }
        }
    }
    uint32_t count; if (!readU32(count) || count>100000) { std::cerr << "invalid_header_count\n"; return 2; }
    // Synthetic KAT label, not an ordinal and not a persistent request identity.
    const std::string label = "fruit-" + fruitHex(uri);
    modsecurity::Transaction tx(&engine,&rules,label.c_str(),nullptr);
    std::cout << "TX\t" << stage << "\tnative.m_id\t" << tx.m_id << "\t" << fruitHex(uri) << "\t" << loadInstance << "\n";
    // Read the public getter immediately after transaction construction, before
    // connection setup or any other lifecycle operation can alter state.
    const int initial_engine_state = tx.getRuleEngineState();
    const char *initial_engine_name = initial_engine_state == 0 ? "Disabled" :
        initial_engine_state == 1 ? "Enabled" : initial_engine_state == 2 ? "DetectionOnly" : "unavailable";
    std::cout << "ENGINE_STATE\t" << stage << "\tinitial\tnative.getRuleEngineState\t"
              << initial_engine_state << "\t" << initial_engine_name << "\n";
    std::cout << "BIND\t" << stage << "\tinitial\tnative.getRuleEngineState\t" << tx.m_id
              << "\t" << initial_engine_state << "\t" << initial_engine_name << "\n";
    const int connection_rc=tx.processConnection("127.0.0.1",12345,dest_addr.c_str(),dest_port);
    phaseResult(stage, tx.m_id, "CONNECTION", true, connection_rc);
    int rc=connection_rc;
    std::string api_version;
    try { api_version=apiVersion(version); } catch (...) { std::cerr << "invalid_http_version\n"; return 2; }
    if (rc>=0) { rc=tx.processURI(uri.c_str(),method.c_str(),api_version.c_str()); phaseResult(stage, tx.m_id, "URI", true, rc); }
    else phaseResult(stage, tx.m_id, "URI", false, 0);
    for(uint32_t i=0;rc>=0 && i<count;i++) { std::string k,v; if(!readBytes(k)||!readBytes(v)){std::cerr<<"truncated_header\n";return 2;} rc=tx.addRequestHeader(reinterpret_cast<const unsigned char*>(k.data()),k.size(),reinterpret_cast<const unsigned char*>(v.data()),v.size()); }
    std::string body; if(!readBytes(body)){std::cerr<<"truncated_body\n";return 2;}
    if(rc>=0) { rc=tx.processRequestHeaders(); phaseResult(stage, tx.m_id, "REQUEST_HEADERS", true, rc); }
    else phaseResult(stage, tx.m_id, "REQUEST_HEADERS", false, 0);
    if(rc>=0 && !body.empty()) rc=tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size());
    if(rc>=0 && !body.empty()) { rc=tx.processRequestBody(); phaseResult(stage, tx.m_id, "REQUEST_BODY", true, rc); }
    else phaseResult(stage, tx.m_id, "REQUEST_BODY", false, 0);
    modsecurity::ModSecurityIntervention intervention{}; bool disrupted=tx.intervention(&intervention);
    std::cout << "BOUND\t" << stage << "\tHEADERS\tnative.m_id\t" << tx.m_id << "\t" << rc << "\tintervention=" << disrupted << "\tstatus=" << (disrupted?intervention.status:0) << "\n";
    std::cout << "request\t" << rc << "\tintervention=" << disrupted << "\tstatus=" << (disrupted?intervention.status:0) << "\n";
    if (framed_response) {
        uint32_t response_status, response_count;
        std::string response_proto, response_body;
        if (!readU32(response_status) || !readBytes(response_proto) || !readU32(response_count) || response_count>100000) { std::cerr << "invalid_response_frame\n"; return 2; }
        for (uint32_t i=0; rc>=0 && i<response_count; ++i) {
            std::string key,value;
            if (!readBytes(key)||!readBytes(value)) { std::cerr << "truncated_response_header\n"; return 2; }
            rc=tx.addResponseHeader(reinterpret_cast<const unsigned char*>(key.data()),key.size(),reinterpret_cast<const unsigned char*>(value.data()),value.size());
        }
        if (!readBytes(response_body)) { std::cerr << "truncated_response_body\n"; return 2; }
        if (rc>=0) { rc=tx.processResponseHeaders(static_cast<int>(response_status),response_proto); phaseResult(stage, tx.m_id, "RESPONSE_HEADERS", true, rc); }
        else phaseResult(stage, tx.m_id, "RESPONSE_HEADERS", false, 0);
        if (rc>=0 && !response_body.empty()) rc=tx.appendResponseBody(reinterpret_cast<const unsigned char*>(response_body.data()),response_body.size());
        if (rc>=0 && !response_body.empty()) { rc=tx.processResponseBody(); phaseResult(stage, tx.m_id, "RESPONSE_BODY", true, rc); }
        else phaseResult(stage, tx.m_id, "RESPONSE_BODY", false, 0);
        modsecurity::ModSecurityIntervention response_intervention{}; bool response_disrupted=tx.intervention(&response_intervention);
        std::cout << "response\t" << rc << "\tintervention=" << response_disrupted << "\tstatus=" << (response_disrupted?response_intervention.status:0) << "\n";
    } else {
        phaseResult(stage, tx.m_id, "RESPONSE_HEADERS", false, 0);
        phaseResult(stage, tx.m_id, "RESPONSE_BODY", false, 0);
    }
    // Logging is the transaction's phase 5. Observe stored messages only after
    // that lifecycle call, while callback records remain a separate channel.
    const int logging_rc = tx.processLogging();
    phaseResult(stage, tx.m_id, "LOGGING", true, logging_rc);
    std::cout << "BOUND\t" << stage << "\tLOGGING\tnative.m_id\t" << tx.m_id << "\t" << logging_rc << "\n";
    for (const auto &m : tx.m_rulesMessages)
        std::cout << "RETAIN\t" << stage << "\tLOGGING\tnative.RuleMessage.m_transaction.m_id\t"
                  << m.m_transaction.m_id << "\t" << m.m_rule.m_ruleId << "\t" << m.getPhase()
                  << "\t" << fruitHex(m.m_message) << "\n";
    // Explicit lifecycle evidence: an empty following rule list is meaningful
    // only when this call completed and the enclosing stage boundary arrives.
    std::cout << "logging\t" << stage << "\t" << logging_rc << "\tstored_channel=observed\n";
    for(const auto &m:tx.m_rulesMessages) std::cout << "rule\t" << m.m_rule.m_ruleId << "\tphase=" << m.getPhase() << "\n";
    return rc<0?1:0;
}

int main(int argc, char **argv) {
    const char *profile_root = nullptr;
    if (argc == 2) profile_root = argv[1]; // Backward-compatible explicit file root.
    else if (argc == 3 && std::string(argv[1]) == "--file-profile") profile_root = argv[2];
    else { std::cerr << "usage: native_runner --file-profile LOCAL_ROOT (binary request/sequence on stdin)\n"; return 2; }
    modsecurity::ModSecurity engine; engine.setConnectorInformation("crs-offline-verification/0.2");
    engine.setServerLogCb(logCallback, modsecurity::RuleMessageLogProperty);
    std::cout << "log_callback\tregistered\n";
    std::cerr << "file_profile\t" << profile_root << "\n";
    modsecurity::RulesSet rules; int loaded=-999;
    try {
        const auto root=std::filesystem::canonical(profile_root);
        const auto binary=std::filesystem::canonical(argv[0]); uint64_t binary_length=0;
        const auto binary_sha=sha256File(binary,binary_length);
        const auto started=std::chrono::duration_cast<std::chrono::microseconds>(
            std::chrono::system_clock::now().time_since_epoch()).count();
        loadInstance=std::to_string(getpid())+"-"+std::to_string(started);
        std::vector<std::filesystem::path> files;
        const auto search_root=std::filesystem::is_regular_file(root)?root.parent_path():root;
        if (std::filesystem::is_regular_file(root)) {
            for (const auto &entry: std::filesystem::directory_iterator(search_root))
                if (entry.is_regular_file() && entry.path().extension()==".conf") files.push_back(entry.path());
        } else for (const auto &entry: std::filesystem::recursive_directory_iterator(root))
            if (entry.is_regular_file() && entry.path().extension()==".conf") files.push_back(entry.path());
        std::sort(files.begin(),files.end());
        for (const auto &file:files) { uint64_t length=0; auto digest=sha256File(file,length);
            std::cout << "PROFILE_FILE\t" << fruitHex(std::filesystem::canonical(file).string())
                      << "\t" << length << "\t" << digest << "\n"; }
        loaded=rules.loadFromUri(profile_root);
        std::cout << "PROFILE_RECEIPT\t1\t" << fruitHex(std::filesystem::path(argv[0]).string())
                  << "\t" << fruitHex(binary.string()) << "\t" << binary_length << "\t" << binary_sha
                  << "\t" << fruitHex(root.string()) << "\t" << started << "\t" << getpid() << "\t" << loadInstance << "\n";
        std::cout << "PROFILE_LOAD\t" << loaded << "\t" << started << "\t" << getpid() << "\n";
    } catch (const std::exception &e) { std::cerr << "profile_receipt_failed\t" << e.what() << "\n"; return 2; }
    std::cout << "load\t" << loaded << "\n";
    if (loaded < 0) { std::cerr << "profile_load_failed\t" << rules.m_parserError.str() << "\n"; return 1; }
    char first[4];
    if (!std::cin.read(first,4)) { std::cerr << "invalid_frame\n"; return 2; }
    if (std::string(first,4)!="MRS1") {
        int rc = processRequest(engine, rules, 1, first);
        std::cout << "stage\t1\tresult=" << rc << "\n";
        return rc;
    }
    uint32_t count;
    if (!readU32(count) || count==0 || count>100000) { std::cerr << "invalid_sequence_count\n"; return 2; }
    int overall=0;
    for (uint32_t i=0; i<count; ++i) {
        int rc=processRequest(engine,rules,i+1);
        std::cout << "stage\t" << (i+1) << "\tresult=" << rc << "\n";
        if (rc!=0 && overall==0) overall=rc;
        if (rc==2) return rc;
    }
    return overall;
}
